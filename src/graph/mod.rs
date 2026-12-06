//! Graphs.
//!
//! Objects are written children first and refer to one another via offsets relative to the start
//! of the object holding the offset. Identical objects, including what they refer to, are written
//! once.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::Result;
use layout::Layout;

mod layout;
mod order;

#[cfg(test)]
mod tests;

/// A graph.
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

/// A type that can be read as part of an object.
///
/// The base is the position of the object, which the offsets of the value are relative to. Values
/// held inline share the base of the object holding them, whereas values referred to via offsets
/// are objects of their own. The parameter conveys the context the value depends on, such as flags
/// held by the object holding it, and is `()` for values that depend on none.
pub trait Read<T = ()>: Sized {
    /// Read a value given the base and the parameter.
    fn read<U: crate::tape::Read>(tape: &mut U, base: u64, parameter: T) -> Result<Self>;
}

/// A type that can be written into a graph.
///
/// The parameter conveys the context the value depends on, as with reading.
pub trait Write<T = ()> {
    /// Write the value into the current object, together with the objects it refers to, given
    /// the parameter.
    fn write(&self, graph: &mut Graph, parameter: T) -> Result<()>;

    /// Write the value, together with the objects it refers to, into a vector given the
    /// parameter.
    fn to_bytes(&self, parameter: T) -> Result<Vec<u8>> {
        let mut graph = Graph::default();
        graph.open();
        graph.put_given(self, parameter)?;
        let root = graph.close()?;
        graph.build(root)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Link {
    position: usize,
    size: Size,
    target: Index,
}

#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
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

    /// Write a value into the current object, together with the objects it refers to.
    #[inline]
    pub fn put<T: Write + ?Sized>(&mut self, value: &T) -> Result<()> {
        value.write(self, ())
    }

    /// Write a value into the current object, together with the objects it refers to, given a
    /// parameter.
    #[inline]
    pub fn put_given<T: Write<U> + ?Sized, U>(&mut self, value: &T, parameter: U) -> Result<()> {
        value.write(self, parameter)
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
    pub fn build(self, root: Index) -> Result<Vec<u8>> {
        if !self.stack.is_empty() {
            raise!("found open objects when building a graph");
        }
        if root.0 >= self.objects.len() {
            raise!("found no object to build a graph from");
        }
        // Offsets that do not fit are dealt with one at a time by attaching their targets to the
        // objects holding them, which brings them as close as possible.
        let mut layout = Layout::new(self.objects, root);
        loop {
            let order = order::order(&layout);
            let positions = layout.place(&order);
            match layout.overflow(&order, &positions) {
                Some((object, link)) => layout.attach(object, link)?,
                _ => return Ok(layout.write(&order, &positions)),
            }
        }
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
    pub(crate) fn count(&self) -> usize {
        match self {
            Self::Two => 2,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

impl<T: Read<U>, U> Read<U> for Box<T> {
    #[inline]
    fn read<V: crate::tape::Read>(tape: &mut V, base: u64, parameter: U) -> Result<Self> {
        T::read(tape, base, parameter).map(Box::new)
    }
}

impl<T: Write<U> + ?Sized, U> Write<U> for Box<T> {
    #[inline]
    fn write(&self, graph: &mut Graph, parameter: U) -> Result<()> {
        (**self).write(graph, parameter)
    }
}

impl<T: Write<U>, U: Clone> Write<U> for [T] {
    fn write(&self, graph: &mut Graph, parameter: U) -> Result<()> {
        for value in self.iter() {
            value.write(graph, parameter.clone())?;
        }
        Ok(())
    }
}

impl<T: Write<U>, U: Clone> Write<U> for Vec<T> {
    #[inline]
    fn write(&self, graph: &mut Graph, parameter: U) -> Result<()> {
        self.as_slice().write(graph, parameter)
    }
}

graph! {
    i8,
    u8,
    i16,
    u16,
    i32,
    i64,
    u32,
    crate::q16,
    crate::q32,
    crate::u24,
    [i8; 4],
    [u8; 3],
    [u8; 4],
    [u8; 10],
}
