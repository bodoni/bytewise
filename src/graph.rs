//! Object graphs.
//!
//! Objects are written children first and refer to one another via offsets relative to the start
//! of the object holding the offset. Identical objects, including what they refer to, are written
//! once.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::Result;

/// An object graph.
#[derive(Debug, Default)]
pub struct Graph {
    objects: Vec<Object>,
    stack: Vec<Object>,
    hashes: HashMap<u64, Vec<usize>>,
}

/// The index of a closed object.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Index(usize);

/// The size of an offset.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Size {
    /// Two bytes.
    Two,
    /// Three bytes.
    Three,
    /// Four bytes.
    Four,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Link {
    position: usize,
    size: Size,
    target: Index,
}

#[derive(Debug, Default, Eq, Hash, PartialEq)]
struct Object {
    bytes: Vec<u8>,
    links: Vec<Link>,
}

impl Graph {
    /// Open an object, which becomes the current one.
    #[inline]
    pub fn open(&mut self) {
        self.stack.push(Object::default());
    }

    /// Write a value into the current object.
    #[inline]
    pub fn give<T: crate::value::Write + ?Sized>(&mut self, value: &T) -> Result<()> {
        value.write(&mut self.current()?.bytes)
    }

    /// Write an offset to a closed object into the current object.
    pub fn link(&mut self, size: Size, target: Index) -> Result<()> {
        if target.0 >= self.objects.len() {
            raise!("found a reference to an object that is not closed");
        }
        let object = self.current()?;
        object.links.push(Link {
            position: object.bytes.len(),
            size,
            target,
        });
        object.bytes.extend(std::iter::repeat_n(0, size.count()));
        Ok(())
    }

    /// Close the current object and return its index.
    ///
    /// If an identical object has been closed before, the current one is discarded, and the
    /// index of the other is returned.
    pub fn close(&mut self) -> Result<Index> {
        let object = match self.stack.pop() {
            Some(object) => object,
            _ => raise!("found no object to close"),
        };
        let mut hasher = DefaultHasher::new();
        object.hash(&mut hasher);
        let indices = self.hashes.entry(hasher.finish()).or_default();
        if let Some(index) = indices
            .iter()
            .copied()
            .find(|index| self.objects[*index] == object)
        {
            return Ok(Index(index));
        }
        indices.push(self.objects.len());
        self.objects.push(object);
        Ok(Index(self.objects.len() - 1))
    }

    /// Return the bytes of an object followed by the objects it refers to, directly or not.
    pub fn finish(self, root: Index) -> Result<Vec<u8>> {
        if !self.stack.is_empty() {
            raise!("found open objects when finishing a graph");
        }
        if root.0 >= self.objects.len() {
            raise!("found no object to finish a graph with");
        }
        let order = order(&self.objects, root);
        let mut positions = vec![0; self.objects.len()];
        let mut size = 0;
        for index in order.iter().copied() {
            positions[index] = size;
            size += self.objects[index].bytes.len();
        }
        let mut bytes = Vec::with_capacity(size);
        for index in order.iter().copied() {
            let start = bytes.len();
            bytes.extend_from_slice(&self.objects[index].bytes);
            for link in self.objects[index].links.iter() {
                let offset = match positions[link.target.0].checked_sub(positions[index]) {
                    Some(value) => value as u64,
                    _ => raise!("found an object placed before the object referring to it"),
                };
                let count = link.size.count();
                if offset >> (8 * count) > 0 {
                    raise!("found an offset that does not fit into {count} bytes ({offset})");
                }
                let position = start + link.position;
                bytes[position..(position + count)]
                    .copy_from_slice(&offset.to_be_bytes()[(8 - count)..]);
            }
        }
        Ok(bytes)
    }

    fn current(&mut self) -> Result<&mut Object> {
        match self.stack.last_mut() {
            Some(object) => Ok(object),
            _ => raise!("found no object to write into"),
        }
    }
}

impl Size {
    #[inline]
    fn count(&self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

// Return the indices of the objects reachable from the root in the order of placement. Since an
// object can refer only to objects closed before it, placing them in the reverse order of
// closing puts every object before the objects it refers to.
fn order(objects: &[Object], root: Index) -> Vec<usize> {
    let mut reachable = vec![false; objects.len()];
    reachable[root.0] = true;
    let mut queue = vec![root.0];
    while let Some(index) = queue.pop() {
        for link in objects[index].links.iter() {
            if !reachable[link.target.0] {
                reachable[link.target.0] = true;
                queue.push(link.target.0);
            }
        }
    }
    (0..objects.len())
        .rev()
        .filter(|index| reachable[*index])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{Graph, Size};

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn errors() {
        let mut graph = Graph::default();
        assert!(graph.give(&1u16).is_err());
        assert!(graph.close().is_err());

        let mut graph = Graph::default();
        graph.open();
        let index = ok!(graph.close());
        graph.open();
        assert!(graph.finish(index).is_err());

        let mut other = Graph::default();
        other.open();
        other.open();
        ok!(other.close());
        let index = ok!(other.close());
        let mut graph = Graph::default();
        graph.open();
        assert!(graph.link(Size::Two, index).is_err());
        assert!(Graph::default().finish(index).is_err());
    }

    #[test]
    fn link() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&[0xaau8; 3]));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.give(&1u8));
        ok!(graph.link(Size::Two, child));
        ok!(graph.link(Size::Three, child));
        ok!(graph.link(Size::Four, child));
        ok!(graph.give(&0u16));
        let root = ok!(graph.close());
        assert_eq!(
            ok!(graph.finish(root)),
            [1, 0, 12, 0, 0, 12, 0, 0, 0, 12, 0, 0, 0xaa, 0xaa, 0xaa],
        );
    }

    #[test]
    fn nest() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        graph.open();
        ok!(graph.give(&2u8));
        let child = ok!(graph.close());
        ok!(graph.link(Size::Two, child));
        let root = ok!(graph.close());
        assert_eq!(ok!(graph.finish(root)), [1, 0, 3, 2]);
    }

    #[test]
    fn overflow() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.give(&vec![0u8; 0xffff][..]));
        let large = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, large));
        ok!(graph.link(Size::Two, child));
        let root = ok!(graph.close());
        assert!(graph.finish(root).is_err());

        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.give(&vec![0u8; 0xffff][..]));
        let large = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, large));
        ok!(graph.link(Size::Three, child));
        let root = ok!(graph.close());
        let bytes = ok!(graph.finish(root));
        assert_eq!(&bytes[..5], [0, 5, 0x01, 0x00, 0x04]);
        assert_eq!(bytes[0x10004], 1);
    }

    #[test]
    fn share() {
        let mut graph = Graph::default();
        let mut parents = vec![];
        for _ in 0..2 {
            graph.open();
            ok!(graph.give(&1u8));
            let child = ok!(graph.close());
            graph.open();
            ok!(graph.give(&2u8));
            ok!(graph.link(Size::Two, child));
            parents.push(ok!(graph.close()));
        }
        assert_eq!(parents[0], parents[1]);
        graph.open();
        ok!(graph.give(&2u8));
        let other = ok!(graph.close());
        assert_ne!(parents[0], other);
        graph.open();
        ok!(graph.link(Size::Two, parents[0]));
        ok!(graph.link(Size::Two, parents[1]));
        ok!(graph.link(Size::Two, other));
        let root = ok!(graph.close());
        assert_eq!(ok!(graph.finish(root)), [0, 7, 0, 7, 0, 6, 2, 2, 0, 3, 1]);
    }

    #[test]
    fn skip() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        ok!(graph.close());
        graph.open();
        ok!(graph.give(&2u8));
        ok!(graph.give(&0u16));
        let root = ok!(graph.close());
        assert_eq!(ok!(graph.finish(root)), [2, 0, 0]);
    }
}
