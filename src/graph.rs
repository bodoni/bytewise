//! Object graphs.
//!
//! Objects are written children first and refer to one another via offsets relative to the start
//! of the object holding the offset. Identical objects, including what they refer to, are written
//! once.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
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

    // Return the distance added when following an offset of the size, which is the reach of the
    // narrower offsets, so that objects behind wider offsets are placed after those behind
    // narrower ones whenever the latter fit.
    #[inline]
    fn penalty(&self) -> u64 {
        match self {
            Self::Two => 0,
            Self::Three => 1 << 16,
            Self::Four => 1 << 24,
        }
    }
}

// Return the distances of the objects from the root, which are the smallest sums of the sizes of
// the objects and the penalties of the offsets along the paths from the root, with the maximum
// for the objects that are not reachable.
fn measure(objects: &[Object], root: Index) -> Vec<u64> {
    let mut distances = vec![u64::MAX; objects.len()];
    distances[root.0] = 0;
    let mut queue = BinaryHeap::from([Reverse((0, root.0))]);
    while let Some(Reverse((distance, index))) = queue.pop() {
        if distance > distances[index] {
            continue;
        }
        for link in objects[index].links.iter() {
            let target = link.target.0;
            let distance = distance + objects[target].bytes.len() as u64 + link.size.penalty();
            if distance < distances[target] {
                distances[target] = distance;
                queue.push(Reverse((distance, target)));
            }
        }
    }
    distances
}

// Return the indices of the objects reachable from the root in the order of placement. An object
// is placed once all the objects referring to it are, and among those that can be placed, the
// one closest to the root is placed first, with ties broken by the order of closing.
fn order(objects: &[Object], root: Index) -> Vec<usize> {
    let distances = measure(objects, root);
    let mut counts = vec![0; objects.len()];
    for (index, object) in objects.iter().enumerate() {
        if distances[index] < u64::MAX {
            for link in object.links.iter() {
                counts[link.target.0] += 1;
            }
        }
    }
    let mut order = Vec::with_capacity(objects.len());
    let mut queue = BinaryHeap::from([Reverse((0, root.0))]);
    while let Some(Reverse((_, index))) = queue.pop() {
        order.push(index);
        for link in objects[index].links.iter() {
            let target = link.target.0;
            counts[target] -= 1;
            if counts[target] == 0 {
                queue.push(Reverse((distances[target], target)));
            }
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::{Graph, Size};

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn distance() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, child));
        let parent = ok!(graph.close());
        graph.open();
        ok!(graph.give(&[0xaau8; 100][..]));
        let large = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, large));
        ok!(graph.link(Size::Two, parent));
        let root = ok!(graph.close());
        let bytes = ok!(graph.finish(root));
        assert_eq!(&bytes[..8], [0, 7, 0, 4, 0, 2, 1, 0xaa]);
        assert_eq!(bytes.len(), 107);
    }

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
    fn parents() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&1u8));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, child));
        ok!(graph.give(&[0xaau8; 100][..]));
        let large = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, child));
        let small = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Two, large));
        ok!(graph.link(Size::Two, small));
        let root = ok!(graph.close());
        let bytes = ok!(graph.finish(root));
        assert_eq!(&bytes[..8], [0, 6, 0, 4, 0, 104, 0, 102]);
        assert_eq!(&bytes[107..], [0xaa, 1]);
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
    #[test]
    fn width() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&[0xaau8; 100][..]));
        let large = ok!(graph.close());
        graph.open();
        ok!(graph.give(&1u8));
        let small = ok!(graph.close());
        graph.open();
        ok!(graph.link(Size::Four, small));
        ok!(graph.link(Size::Two, large));
        let root = ok!(graph.close());
        let bytes = ok!(graph.finish(root));
        assert_eq!(&bytes[..7], [0, 0, 0, 106, 0, 6, 0xaa]);
        assert_eq!(bytes[106], 1);
    }
}
