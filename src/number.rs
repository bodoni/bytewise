macro_rules! implement {
    ($(#[$attribute:meta])* pub $name:ident($kind:ty | $fraction:literal)) => {
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
        pub struct $name(pub $kind);

        impl From<$name> for f32 {
            #[inline]
            fn from(number: $name) -> Self {
                const SCALE: f32 = (1 << $fraction) as f32;
                (number.0 as f32) / SCALE
            }
        }

        impl crate::value::Read for $name {
            #[inline]
            fn read<T: crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                Ok($name(tape.take()?))
            }
        }

        impl crate::value::Write for $name {
            #[inline]
            fn write<T: crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                tape.give(&self.0)
            }
        }
    }
}

implement! {
    /// A fixed-point number in format Q2.14.
    #[allow(non_camel_case_types)]
    pub q16(i16 | 14)
}

implement! {
    /// A fixed-point number in format Q16.16.
    #[allow(non_camel_case_types)]
    pub q32(i32 | 16)
}

/// An unsigned 24-bit integer.
#[allow(non_camel_case_types)]
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct u24(pub u32);

impl From<u24> for u32 {
    #[inline]
    fn from(number: u24) -> Self {
        number.0
    }
}

impl crate::value::Read for u24 {
    #[inline]
    fn read<T: crate::tape::Read>(tape: &mut T) -> crate::Result<Self> {
        let value: [u8; 3] = tape.take()?;
        Ok(u24(u32::from_be_bytes([0, value[0], value[1], value[2]])))
    }
}

impl crate::value::Write for u24 {
    fn write<T: crate::tape::Write>(&self, tape: &mut T) -> crate::Result<()> {
        let value = self.0.to_be_bytes();
        if value[0] != 0 {
            raise!("found too large a 24-bit integer");
        }
        tape.give(&[value[1], value[2], value[3]])
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::{q16, u24};
    use crate::tape::Read;
    use crate::value::Write;

    #[test]
    fn q16_from() {
        let cases: Vec<(i16, f32)> = vec![
            (0x7fff, 1.999939),
            (0x7000, 1.75),
            (0x0001, 0.000061),
            (0x0000, 0.0),
            (-0x0001, -0.000061),
            (-0x8000, -2.0),
        ];
        for (input, output) in cases.into_iter() {
            let input: f32 = q16(input).into();
            assert!((input - output).abs() < 1e-4, "{} != {}", input, output);
        }
    }

    #[test]
    fn u24_from() {
        assert_eq!(u32::from(u24(0x010203)), 0x010203);
    }

    #[test]
    fn u24_read() {
        let mut tape = Cursor::new(vec![0x01, 0x02, 0x03, 0xff, 0xff, 0xff]);
        assert_eq!(tape.take::<u24>().unwrap(), u24(0x010203));
        assert_eq!(tape.take::<u24>().unwrap(), u24(0xffffff));
        assert!(tape.take::<u24>().is_err());
    }

    #[test]
    fn u24_write() {
        assert_eq!(u24(0x010203).to_bytes().unwrap(), [0x01, 0x02, 0x03]);
        assert_eq!(u24(0xffffff).to_bytes().unwrap(), [0xff, 0xff, 0xff]);
        assert!(u24(0x1000000).to_bytes().is_err());
    }
}
