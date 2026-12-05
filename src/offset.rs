//! Offsets.
//!
//! An offset holds the value it refers to. It is read as part of an object, whose position the
//! offset is relative to, and written into a graph, which places the value as an object of its own
//! and computes the offset. A null offset corresponds to `None` when the offset is optional.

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

// Read an offset and then the value it refers to relative to a base given a parameter, leaving the
// tape right after the offset. The value is read with its own position as its base. A null offset
// results in no value.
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

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Offset16, Offset24, Offset32};
    use crate::graph::{Graph, Read as _};
    use crate::tape::Read as _;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn deref() {
        let mut offset = Offset16(1u16);
        *offset += 1;
        assert_eq!(*offset, 2);
        assert_eq!(Offset16::from(2u16), offset);
    }

    #[test]
    fn null() {
        let mut tape = Cursor::new(vec![0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        ok!(tape.take::<u8>());
        assert!(Offset16::<u8>::read(&mut tape, 0, ()).is_err());
        tape.set_position(1);
        assert_eq!(ok!(Option::<Offset16<u8>>::read(&mut tape, 0, ())), None);
        assert_eq!(ok!(Option::<Offset24<u8>>::read(&mut tape, 0, ())), None);
        assert_eq!(ok!(Option::<Offset32<u8>>::read(&mut tape, 0, ())), None);
        assert_eq!(tape.position(), 10);
    }

    #[test]
    fn read() {
        #[rustfmt::skip]
        let mut tape = Cursor::new(vec![
            0xff,
            0, 9,
            0, 0, 10,
            0, 0, 0, 11,
            1, 2, 3,
        ]);
        ok!(tape.take::<u8>());
        assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 1, ())), Offset16(1));
        assert_eq!(ok!(Offset24::<u8>::read(&mut tape, 1, ())), Offset24(2));
        assert_eq!(
            ok!(Option::<Offset32<u8>>::read(&mut tape, 1, ())),
            Some(Offset32(3)),
        );
        assert_eq!(tape.position(), 10);
        assert!(Offset16::<u8>::read(&mut tape, 1, ()).is_err());
    }

    #[test]
    fn write() {
        let mut graph = Graph::default();
        graph.open();
        ok!(graph.give(&0xffu8));
        ok!(graph.put(&Offset16(2u16)));
        ok!(graph.put(&Some(Offset24(3u8))));
        ok!(graph.put(&None::<Offset32<u8>>));
        ok!(graph.put(&vec![Offset16(4u8), Offset16(4u8)]));
        let root = ok!(graph.close());
        let bytes = ok!(graph.build(root));
        assert_eq!(bytes.len(), 14 + 2 + 1 + 1);
        assert_eq!(bytes[10..12], bytes[12..14]);
        let mut tape = Cursor::new(bytes);
        ok!(tape.take::<u8>());
        assert_eq!(ok!(Offset16::<u16>::read(&mut tape, 0, ())), Offset16(2));
        assert_eq!(
            ok!(Option::<Offset24<u8>>::read(&mut tape, 0, ())),
            Some(Offset24(3)),
        );
        assert_eq!(ok!(Option::<Offset32<u8>>::read(&mut tape, 0, ())), None);
        assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 0, ())), Offset16(4));
        assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 0, ())), Offset16(4));
    }
}
