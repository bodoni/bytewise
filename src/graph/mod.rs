//! Object graphs.
//!
//! Objects are written children first and refer to one another via offsets relative to the start
//! of the object holding the offset. Identical objects, including what they refer to, are written
//! once.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::Result;

mod order;

#[cfg(test)]
mod tests;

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
        let order = order::order(&self.objects, root);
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
