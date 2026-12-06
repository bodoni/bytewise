//! Types that can be read and written given a parameter.
//!
//! The parameter conveys the context a value depends on, such as flags or a count held elsewhere.

use crate::Result;

/// A type that can be read given a parameter.
pub trait Read<T>: Sized {
    /// Read a value given the parameter.
    fn read<U: crate::tape::Read>(tape: &mut U, parameter: T) -> Result<Self>;
}

/// A type that can be written given a parameter.
pub trait Write<T> {
    /// Write the value given the parameter.
    fn write<U: crate::tape::Write>(&self, tape: &mut U, parameter: T) -> Result<()>;

    /// Write the value into a vector given the parameter.
    fn to_bytes(&self, parameter: T) -> Result<Vec<u8>> {
        let mut cursor = std::io::Cursor::new(vec![]);
        self.write(&mut cursor, parameter)?;
        Ok(cursor.into_inner())
    }
}

impl<T: crate::value::Read> Read<usize> for Vec<T> {
    fn read<U: crate::tape::Read>(tape: &mut U, count: usize) -> Result<Self> {
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(crate::value::Read::read(tape)?);
        }
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{Read, Write};
    use crate::Result;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    struct Repeat(u8);

    impl Write<usize> for Repeat {
        fn write<T: crate::tape::Write>(&self, tape: &mut T, count: usize) -> Result<()> {
            for _ in 0..count {
                tape.give(&self.0)?;
            }
            Ok(())
        }
    }

    #[test]
    fn read() {
        let values: Vec<u8> = ok!(Read::read(&mut Cursor::new(vec![1, 2, 3]), 2));
        assert_eq!(values, [1, 2]);
    }

    #[test]
    fn to_bytes() {
        assert_eq!(ok!(Repeat(7).to_bytes(3)), [7, 7, 7]);
    }
}
