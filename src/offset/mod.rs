//! Offsets.
//!
//! An offset holds the value it refers to. It is read relative to the position of the object
//! holding it, and written into a graph, which places the value as an object of its own. A null
//! offset corresponds to `None` when the offset is optional.

#[cfg(test)]
mod tests;

use crate::Result;

macro_rules! implement {
    ($(#[$attribute:meta])* pub $name:ident($type:ty, $size:ident)) => {
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name<T>(pub T);

        dereference! { $name<T>::0 => T }

        impl<T> From<T> for $name<T> {
            #[inline]
            fn from(value: T) -> Self {
                Self(value)
            }
        }

        impl<T: crate::graph::Read<U>, U> crate::graph::Read<U> for $name<T> {
            fn read<V: crate::tape::Read>(tape: &mut V, base: u64, parameter: U) -> Result<Self> {
                match take::<$type, _, _, _>(tape, base, parameter)? {
                    Some(value) => Ok(Self(value)),
                    _ => raise!("found a null offset where a value is required"),
                }
            }
        }

        impl<T: crate::graph::Read<U>, U> crate::graph::Read<U> for Option<$name<T>> {
            #[inline]
            fn read<V: crate::tape::Read>(tape: &mut V, base: u64, parameter: U) -> Result<Self> {
                Ok(take::<$type, _, _, _>(tape, base, parameter)?.map($name))
            }
        }

        impl<T: crate::graph::Write<U>, U> crate::graph::Write<U> for $name<T> {
            fn write(&self, graph: &mut crate::graph::Graph, parameter: U) -> Result<()> {
                graph.open();
                graph.put_given(&self.0, parameter)?;
                let index = graph.close()?;
                graph.link(crate::graph::Size::$size, index)
            }
        }

        impl<T: crate::graph::Write<U>, U> crate::graph::Write<U> for Option<$name<T>> {
            #[inline]
            fn write(&self, graph: &mut crate::graph::Graph, parameter: U) -> Result<()> {
                match self {
                    Some(value) => graph.put_given(value, parameter),
                    _ => graph.give(&<$type>::default()),
                }
            }
        }
    };
}

implement! {
    /// A 16-bit offset.
    pub Offset16(u16, Two)
}

implement! {
    /// A 24-bit offset.
    pub Offset24(crate::u24, Three)
}

implement! {
    /// A 32-bit offset.
    pub Offset32(u32, Four)
}

// Read an offset relative to a base and then the value it refers to, leaving the tape right after
// the offset. A null offset gives no value.
fn take<T, U, V, W>(tape: &mut W, base: u64, parameter: U) -> Result<Option<V>>
where
    T: crate::value::Read + Into<u32>,
    V: crate::graph::Read<U>,
    W: crate::tape::Read,
{
    let offset = tape.take::<T>()?.into();
    if offset == 0 {
        return Ok(None);
    }
    tape.stay(|tape| {
        let position = base + offset as u64;
        tape.jump(position)?;
        V::read(tape, position, parameter).map(Some)
    })
}
