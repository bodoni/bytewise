//! Offsets.
//!
//! An offset holds the value it refers to. It is read given the position of the structure holding
//! it, which the offset is relative to, and a null offset is read into `None` when the offset is
//! optional.

use crate::Result;

macro_rules! implement {
    ($(#[$attribute:meta])* pub $name:ident($type:ty)) => {
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name<T>(pub T);

        impl<T> std::ops::Deref for $name<T> {
            type Target = T;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl<T> std::ops::DerefMut for $name<T> {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl<T> From<T> for $name<T> {
            #[inline]
            fn from(value: T) -> Self {
                Self(value)
            }
        }

        impl<T: crate::value::Read> crate::walue::Read<'static> for $name<T> {
            type Parameter = u64;

            fn read<U: crate::tape::Read>(tape: &mut U, position: u64) -> Result<Self> {
                match take::<$type, _, _>(tape, position)? {
                    Some(value) => Ok(Self(value)),
                    _ => raise!("found a null offset where a value is required"),
                }
            }
        }

        impl<T: crate::value::Read> crate::walue::Read<'static> for Option<$name<T>> {
            type Parameter = u64;

            #[inline]
            fn read<U: crate::tape::Read>(tape: &mut U, position: u64) -> Result<Self> {
                Ok(take::<$type, _, _>(tape, position)?.map($name))
            }
        }
    };
}

implement! {
    /// A 16-bit offset.
    pub Offset16(u16)
}

implement! {
    /// A 24-bit offset.
    pub Offset24(crate::u24)
}

implement! {
    /// A 32-bit offset.
    pub Offset32(u32)
}

// Read an offset and then the value it refers to relative to a position, leaving the tape right
// after the offset. A null offset results in no value.
fn take<O, T, U>(tape: &mut U, position: u64) -> Result<Option<T>>
where
    O: crate::value::Read + Into<u32>,
    T: crate::value::Read,
    U: crate::tape::Read,
{
    let offset = tape.take::<O>()?.into();
    if offset == 0 {
        return Ok(None);
    }
    tape.stay(|tape| {
        tape.jump(position + offset as u64)?;
        tape.take().map(Some)
    })
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Offset16, Offset24, Offset32};
    use crate::tape::Read;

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
        assert!(tape.take_given::<Offset16<u8>>(0).is_err());
        tape.set_position(1);
        assert_eq!(ok!(tape.take_given::<Option<Offset16<u8>>>(0)), None);
        assert_eq!(ok!(tape.take_given::<Option<Offset24<u8>>>(0)), None);
        assert_eq!(ok!(tape.take_given::<Option<Offset32<u8>>>(0)), None);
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
        assert_eq!(ok!(tape.take_given::<Offset16<u8>>(1)), Offset16(1));
        assert_eq!(ok!(tape.take_given::<Offset24<u8>>(1)), Offset24(2));
        assert_eq!(
            ok!(tape.take_given::<Option<Offset32<u8>>>(1)),
            Some(Offset32(3)),
        );
        assert_eq!(tape.position(), 10);
        assert!(tape.take_given::<Offset16<u8>>(1).is_err());
    }
}
