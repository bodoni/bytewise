//! Types that can read and write.

use crate::Result;

/// A type that can read.
pub trait Read: std::io::Read + std::io::Seek + Sized {
    /// Move to a position and return it.
    #[inline]
    fn jump(&mut self, position: u64) -> Result<u64> {
        self.seek(std::io::SeekFrom::Start(position))
    }

    /// Read a value at an offset from a position.
    #[inline]
    fn jump_take<T, U>(&mut self, position: u64, offset: U) -> Result<T>
    where
        T: crate::value::Read,
        U: TryInto<u64>,
    {
        self.jump(add(position, offset)?)?;
        self.take()
    }

    /// Read a value given a parameter at an offset from a position.
    #[inline]
    fn jump_take_given<T, U, V>(&mut self, position: u64, offset: U, parameter: V) -> Result<T>
    where
        T: crate::walue::Read<V>,
        U: TryInto<u64>,
    {
        self.jump(add(position, offset)?)?;
        self.take_given(parameter)
    }

    /// Read a value at an offset from a position unless the offset is zero.
    #[inline]
    fn jump_take_maybe<T, U>(&mut self, position: u64, offset: U) -> Result<Option<T>>
    where
        T: crate::value::Read,
        U: TryInto<u64>,
    {
        let position = match add(position, offset)? {
            value if value == position => return Ok(None),
            value => value,
        };
        self.jump(position)?;
        self.take().map(Some)
    }

    /// Read a value without moving.
    #[inline]
    fn peek<T: crate::value::Read>(&mut self) -> Result<T> {
        self.stay(|tape| crate::value::Read::read(tape))
    }

    /// Return the current position.
    #[inline]
    fn position(&mut self) -> Result<u64> {
        self.stream_position()
    }

    /// Call a function and return to the current position.
    fn stay<F, T>(&mut self, body: F) -> Result<T>
    where
        F: FnOnce(&mut Self) -> Result<T>,
    {
        let position = self.position()?;
        let result = body(self);
        self.jump(position)?;
        result
    }

    /// Read a value.
    #[inline]
    fn take<T: crate::value::Read>(&mut self) -> Result<T> {
        crate::value::Read::read(self)
    }

    /// Read a number of bytes.
    #[inline]
    fn take_bytes(&mut self, count: usize) -> Result<Vec<u8>> {
        let mut buffer = vec![0; count];
        self.read_exact(&mut buffer)?;
        Ok(buffer)
    }

    /// Read a value given a parameter.
    #[inline]
    fn take_given<T: crate::walue::Read<U>, U>(&mut self, parameter: U) -> Result<T> {
        crate::walue::Read::read(self, parameter)
    }
}

/// A type that can write.
pub trait Write: std::io::Write + Sized {
    /// Write a value.
    #[inline]
    fn give<T: crate::value::Write + ?Sized>(&mut self, value: &T) -> Result<()> {
        crate::value::Write::write(value, self)
    }

    /// Write a value given a parameter.
    #[inline]
    fn give_given<T, U>(&mut self, value: &T, parameter: U) -> Result<()>
    where
        T: crate::walue::Write<U> + ?Sized,
    {
        crate::walue::Write::write(value, self, parameter)
    }

    /// Write bytes.
    #[inline]
    fn give_bytes(&mut self, value: &[u8]) -> Result<()> {
        self.write_all(value)
    }
}

impl<T: std::io::Read + std::io::Seek> Read for T {}

impl<T: std::io::Write> Write for T {}

// Return a position shifted by an offset, failing if the offset is negative or too large.
fn add<T: TryInto<u64>>(position: u64, offset: T) -> Result<u64> {
    match offset
        .try_into()
        .ok()
        .and_then(|offset| position.checked_add(offset))
    {
        Some(value) => Ok(value),
        _ => raise!("found a malformed offset"),
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::Read;

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    #[test]
    fn jump_take() {
        let mut tape = Cursor::new(vec![0xff, 0, 1, 2, 3]);
        assert_eq!(ok!(tape.jump_take::<u16, _>(1, 1u16)), 0x0102);
        assert_eq!(ok!(tape.jump_take::<u8, _>(1, 2usize)), 2);
        assert!(tape.jump_take::<u8, _>(1, -1i32).is_err());
        assert!(tape.jump_take::<u8, _>(u64::MAX, 1u8).is_err());
    }

    #[test]
    fn jump_take_given() {
        let mut tape = Cursor::new(vec![0xff, 0, 1, 2, 3]);
        let values: Vec<u8> = ok!(tape.jump_take_given(1, 1u32, 3));
        assert_eq!(values, [1, 2, 3]);
    }

    #[test]
    fn jump_take_maybe() {
        let mut tape = Cursor::new(vec![0xff, 0, 1, 2, 3]);
        assert_eq!(ok!(tape.jump_take_maybe::<u8, _>(1, 0u16)), None);
        assert_eq!(ok!(tape.jump_take_maybe::<u8, _>(1, 1u16)), Some(1));
    }
}
