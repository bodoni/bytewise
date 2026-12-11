#[cfg(test)]
mod tests;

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

        impl From<f32> for $name {
            /// Round to the nearest representable number, saturating at the bounds.
            #[inline]
            fn from(number: f32) -> Self {
                const SCALE: f32 = (1 << $fraction) as f32;
                $name((number * SCALE).round() as $kind)
            }
        }

        impl crate::value::Read for $name {
            #[inline]
            fn read<T: crate::tape::Read>(tape: &mut T) -> crate::Result<Self> {
                Ok($name(tape.take()?))
            }
        }

        impl crate::value::Write for $name {
            #[inline]
            fn write<T: crate::tape::Write>(&self, tape: &mut T) -> crate::Result<()> {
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
