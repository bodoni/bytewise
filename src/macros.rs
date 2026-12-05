/// Implement choices.
#[macro_export]
macro_rules! choices {
    ($(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:literal => $variant:ident,)*
        _ => $other:ident,
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub enum $name {
            #[default]
            $($variant,)*
            $other($type),
        }

        impl From<$name> for $type {
            fn from(value: $name) -> $type {
                match value {
                    $($name::$variant => $value,)*
                    $name::$other(value) => value,
                }
            }
        }

        impl From<$type> for $name {
            fn from(value: $type) -> $name {
                match value {
                    $($value => $name::$variant,)*
                    value => $name::$other(value),
                }
            }
        }

        impl $crate::value::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                match tape.take::<$type>()? {
                    $($value => Ok($name::$variant),)*
                    value => Ok($name::$other(value)),
                }
            }
        }

        impl $crate::value::Write for $name {
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                let value: $type = match self {
                    $($name::$variant => $value,)*
                    $name::$other(value) => *value,
                };
                tape.give(&value)
            }
        }

        $crate::graph! { $name }
    );
    ($(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub enum $name {
            #[default]
            $($variant = $value,)*
        }

        impl From<$name> for $type {
            #[inline]
            fn from(value: $name) -> $type {
                value as $type
            }
        }

        impl TryFrom<$type> for $name {
            type Error = $crate::Error;

            #[inline]
            fn try_from(value: $type) -> $crate::Result<$name> {
                match value {
                    $($value => Ok($name::$variant),)*
                    value => $crate::raise!(
                        concat!(
                            "found a malformed field of type ",
                            module_path!(), "::", stringify!($name),
                            " with value {:?}",
                        ),
                        value,
                    ),
                }
            }
        }

        impl $crate::value::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                match tape.take::<$type>()? {
                    $($value => Ok($name::$variant),)*
                    value => $crate::raise!(
                        concat!(
                            "found a malformed field of type ",
                            module_path!(), "::", stringify!($name),
                            " with value {:?}",
                        ),
                        value,
                    ),
                }
            }
        }

        impl $crate::value::Write for $name {
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                let value: $type = match self {
                    $($name::$variant => $value,)*
                };
                tape.give(&value)
            }
        }

        $crate::graph! { $name }
    );
    ($(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:expr => $variant:ident($string:expr),)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        pub enum $name {
            #[default]
            $($variant = $value,)*
        }

        impl From<$name> for $type {
            #[inline]
            fn from(value: $name) -> Self {
                value as $type
            }
        }

        impl From<$name> for &'static str {
            #[inline]
            fn from(value: $name) -> Self {
                match value {
                    $($name::$variant => $string,)*
                }
            }
        }

        impl TryFrom<$type> for $name {
            type Error = $crate::Error;

            fn try_from(value: $type) -> $crate::Result<$name> {
                match value {
                    $($value => Ok($name::$variant),)*
                    value => $crate::raise!(
                        concat!(
                            "found a malformed field of type ",
                            module_path!(), "::", stringify!($name),
                            " with value {:?}",
                        ),
                        value,
                    ),
                }
            }
        }

        impl $crate::value::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                match tape.take::<$type>()? {
                    $($value => Ok($name::$variant),)*
                    value => $crate::raise!(
                        concat!(
                            "found a malformed field of type ",
                            module_path!(), "::", stringify!($name),
                            " with value {:?}",
                        ),
                        value,
                    ),
                }
            }
        }

        impl $crate::value::Write for $name {
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                let value: $type = match self {
                    $($name::$variant => $value,)*
                };
                tape.give(&value)
            }
        }

        $crate::graph! { $name }
    );
}

#[doc(hidden)]
#[macro_export]
macro_rules! dereference {
    (@itemize $($one:item)*) => ($($one)*);
    (@immutable $name:ident::$field:tt => $target:ty) => (dereference! {
        @itemize

        impl std::ops::Deref for $name {
            type Target = $target;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.$field
            }
        }
    });
    (@immutable $name:ident<$life:tt>::$field:tt => $target:ty) => (dereference! {
        @itemize

        impl<$life> std::ops::Deref for $name<$life> {
            type Target = $target;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.$field
            }
        }
    });
    ($name:ident::$field:tt => $target:ty) => (dereference! {
        @itemize

        impl std::ops::Deref for $name {
            type Target = $target;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.$field
            }
        }

        impl std::ops::DerefMut for $name {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.$field
            }
        }
    });
    ($name:ident<$life:tt>::$field:tt => $target:ty) => (dereference! {
        @itemize

        impl<$life> std::ops::Deref for $name<$life> {
            type Target = $target;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.$field
            }
        }

        impl<$life> std::ops::DerefMut for $name<$life> {
            #[inline]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.$field
            }
        }
    });
}

/// Create an error.
#[macro_export]
macro_rules! error {
    (@from $error:ident, $($argument:tt)*) => (
        Err(
            std::io::Error::new(
                std::io::ErrorKind::Other,
                $crate::ErrorWithSource {
                    description: format!($($argument)*),
                    source: $error,
                },
            )
        )
    );
    ($($argument:tt)*) => (
        Err(std::io::Error::new(std::io::ErrorKind::Other, format!($($argument)*)))
    );
}

/// Implement flags.
#[macro_export]
macro_rules! flags {
    ($(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        flags!(@define $(#[$attribute])* pub $name($type) { $($value => $variant,)* });
        flags!(@read pub $name($type));
        flags!(@write pub $name($type));
    );
    (@define $(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Default, Eq, PartialEq)]
        pub struct $name(pub $type);

        impl $name {
            $(
                #[inline]
                pub fn $variant(&self) -> bool {
                    self.0 & $value > 0
                }
            )*
        }

        impl std::fmt::Debug for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(formatter, concat!(stringify!($name), "({:#b})"), self.0)
            }
        }

        impl std::fmt::Display for $name {
            #[inline]
            fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                std::fmt::Debug::fmt(self, formatter)
            }
        }

        impl From<$name> for $type {
            #[inline]
            fn from(flags: $name) -> $type {
                flags.0
            }
        }
    );
    (@read pub $name:ident($type:ty)) => (
        impl $crate::value::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                let value = $name(tape.take::<$type>()?);
                if value.is_invalid() {
                    $crate::raise!(
                        concat!(
                            "found a malformed field of type ",
                            module_path!(), "::", stringify!($name),
                            " with value {:#b}",
                        ),
                        value.0,
                    );
                }
                Ok(value)
            }
        }

        $crate::graph! { @read $name }
    );
    (@write pub $name:ident($type:ty)) => (
        impl $crate::value::Write for $name {
            #[inline]
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                tape.give(&self.0)
            }
        }

        $crate::graph! { @write $name }
    );
}

/// Implement reading and writing as part of objects for values read and written on their own.
#[macro_export]
macro_rules! graph {
    (@read $($type:ty),+ $(,)?) => ($(
        impl $crate::graph::Read for $type {
            #[inline]
            fn read<T: $crate::tape::Read>(tape: &mut T, _: u64) -> $crate::Result<Self> {
                tape.take()
            }
        }
    )+);
    (@write $($type:ty),+ $(,)?) => ($(
        impl $crate::graph::Write for $type {
            #[inline]
            fn write(&self, graph: &mut $crate::graph::Graph) -> $crate::Result<()> {
                graph.give(self)
            }
        }
    )+);
    ($($type:ty),+ $(,)?) => (
        $crate::graph! { @read $($type),+ }
        $crate::graph! { @write $($type),+ }
    );
}

/// Raise an exception.
#[macro_export]
macro_rules! raise {
    ($($argument:tt)*) => ($crate::error!($($argument)*)?);
}

/// Implement a table.
///
/// A table is defined, read, and written by default; `@read` limits it to being defined and read,
/// and `@define` to being defined. Fields are read and written in order. A field followed by
/// `[count]` is an array whose length is given by the field `count`, which is written as the
/// length of the array. A field followed by `= { value }` is a constant checked when read. A field
/// followed by a closure is read via the closure, which receives the table read so far, the tape,
/// and optionally the base, and is written as it is, so tables whose closures do not mirror
/// writing are to be marked `@read`.
#[macro_export]
macro_rules! table {
    ($(#[$attribute:meta])* pub $name:ident {
        $(
            $field:ident ($($type:tt)+) $([$count:ident])? $(= $value:block)?
            $(|$($argument:tt),+| $body:block)?,
        )*
    }) => (
        table! {
            @define
            $(#[$attribute])* pub $name { $($field ($($type)+),)* }
        }
        table! {
            @internal @read
            pub $name {
                $($field ($($type)+) [$($count)?] [$($value)?] $(|$($argument),+| $body)?,)*
            }
        }
        table! {
            @internal @write
            pub $name { $($field [$($count)?],)* }
        }
    );
    (@define $(#[$attribute:meta])* pub $name:ident { $($field:ident ($type:ty),)* }) => (
        $(#[$attribute])*
        #[derive(Clone, Debug, Default)]
        pub struct $name { $(pub $field: $type,)* }
    );
    (@read $(#[$attribute:meta])* pub $name:ident {
        $(
            $field:ident ($($type:tt)+) $([$count:ident])? $(= $value:block)?
            $(|$($argument:tt),+| $body:block)?,
        )*
    }) => (
        table! {
            @define
            $(#[$attribute])* pub $name { $($field ($($type)+),)* }
        }
        table! {
            @internal @read
            pub $name {
                $($field ($($type)+) [$($count)?] [$($value)?] $(|$($argument),+| $body)?,)*
            }
        }
    );

    (@internal @read pub $name:ident {
        $(
            $field:ident ($type:ty) [$($count:ident)?] [$($value:block)?]
            $(|$($argument:tt),+| $body:block)?,
        )*
    }) => (
        impl $crate::graph::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T, base: u64) -> $crate::Result<Self> {
                let mut table: $name = $name::default();
                $(
                    table.$field = table!(
                        @internal @take $name, table.$field, tape, base
                        [$type] [$($count)?] [$($value)?] $(|$($argument),+| $body)?
                    );
                )*
                Ok(table)
            }
        }

        impl $crate::value::Read for $name {
            #[inline]
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                let base = tape.position()?;
                $crate::graph::Read::read(tape, base)
            }
        }
    );
    (@internal @take $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] []) => (
        $crate::graph::Read::read($tape, $base)?
    );
    (@internal @take $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [$count:ident] []) => ({
        let count = match usize::try_from($this.$count) {
            Ok(count) => count,
            _ => $crate::raise!(
                concat!(
                    "found a malformed field ",
                    module_path!(), "::", stringify!($name), "::", stringify!($count),
                ),
            ),
        };
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push($crate::graph::Read::read($tape, $base)?);
        }
        values
    });
    (@internal @take $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [$value:block]) => ({
        let value: $type = $crate::graph::Read::read($tape, $base)?;
        if value != $value {
            $crate::raise!(
                concat!(
                    "found a malformed field ",
                    module_path!(), "::", stringify!($name), "::", stringify!($field),
                    " with value {:?} unequal to {:?}",
                ),
                value,
                $value,
            );
        }
        value
    });
    (@internal @take $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] |$this_:tt, $tape_:tt| $body:block) => ({
        #[inline]
        fn read<T: $crate::tape::Read>(
            $this_: &$name,
            $tape_: &mut T,
        ) -> $crate::Result<$type> $body
        read(&$this, $tape)?
    });
    (@internal @take $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] |$this_:tt, $tape_:tt, $base_:tt| $body:block) => ({
        #[inline]
        fn read<T: $crate::tape::Read>(
            $this_: &$name,
            $tape_: &mut T,
            $base_: u64,
        ) -> $crate::Result<$type> $body
        read(&$this, $tape, $base)?
    });

    (@internal @write pub $name:ident { $($field:ident [$($count:ident)?],)* }) => (
        impl $crate::graph::Write for $name {
            fn write(&self, graph: &mut $crate::graph::Graph) -> $crate::Result<()> {
                $(let $field = &self.$field;)*
                $(table!(@internal @count $name, $field [$($count)?]);)*
                $($crate::graph::Write::write($field, graph)?;)*
                Ok(())
            }
        }

        impl $crate::value::Write for $name {
            #[inline]
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                tape.give_bytes(&$crate::graph::Write::to_bytes(self)?)
            }
        }
    );
    (@internal @count $name:ident, $field:ident []) => ();
    (@internal @count $name:ident, $field:ident [$count:ident]) => (
        let $count = &{
            #[inline]
            fn convert<T: TryFrom<usize>>(_: &T, value: usize) -> Option<T> {
                T::try_from(value).ok()
            }

            match convert($count, $field.len()) {
                Some(value) => value,
                _ => $crate::raise!(
                    concat!(
                        "found too many values in ",
                        module_path!(), "::", stringify!($name), "::", stringify!($field),
                    ),
                ),
            }
        };
    );
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use crate::offset::Offset16;
    use crate::tape::Read as _;
    use crate::value::{Read as _, Write as _};

    macro_rules! ok(($result:expr) => ($result.unwrap()));

    choices! {
        pub Open(u8) {
            1 => One,
            _ => Other,
        }
    }

    choices! {
        pub Closed(u8) {
            1 => One,
            2 => Two,
        }
    }

    choices! {
        pub Named(u8) {
            1 => One("one"),
        }
    }

    flags! {
        pub Flags(u8) {
            0b0000_0001 => is_set,
            0b1111_1110 => is_invalid,
        }
    }

    table! {
        @read
        pub Closures {
            count (u16),

            values (Vec<u8>) |this, tape| {
                tape.take_given(this.count as usize)
            },

            base (u64) |_, _, base| {
                Ok(base)
            },
        }
    }

    table! {
        pub Header {
            tag    (u16             ),
            record (Offset16<Record>),
        }
    }

    table! {
        pub List {
            version (u16        ) = { 1 },
            count   (u16        ),
            headers (Vec<Header>) [count],
        }
    }

    table! {
        pub Record {
            value (u16),
        }
    }

    table! {
        pub Kinds {
            open   (Open  ),
            closed (Closed),
            named  (Named ),
            flags  (Flags ),
        }
    }

    table! {
        pub Small {
            count  (u8     ),
            values (Vec<u8>) [count],
        }
    }

    #[test]
    fn closures() {
        let mut tape = Cursor::new(vec![0xff, 0, 2, 5, 6]);
        ok!(tape.take::<u8>());
        let table = ok!(Closures::read(&mut tape));
        assert_eq!(table.values, [5, 6]);
        assert_eq!(table.base, 1);
    }

    #[test]
    fn count() {
        let table = Small {
            count: 0,
            values: vec![1, 2],
        };
        assert_eq!(ok!(table.to_bytes()), [2, 1, 2]);
        let table = Small {
            count: 0,
            values: vec![0; 256],
        };
        assert!(table.to_bytes().is_err());
    }

    #[test]
    fn kinds() {
        let table = ok!(Kinds::read(&mut Cursor::new(vec![3, 2, 1, 1])));
        assert_eq!(table.open, Open::Other(3));
        assert_eq!(table.closed, Closed::Two);
        assert_eq!(table.named, Named::One);
        assert!(table.flags.is_set());
        assert_eq!(ok!(table.to_bytes()), [3, 2, 1, 1]);
        assert!(Kinds::read(&mut Cursor::new(vec![3, 3, 1, 1])).is_err());
        assert!(Kinds::read(&mut Cursor::new(vec![3, 2, 1, 2])).is_err());
    }

    #[test]
    fn read() {
        #[rustfmt::skip]
        let mut tape = Cursor::new(vec![
            0xff,
            0, 1,
            0, 2,
            0, 7, 0, 12,
            0, 8, 0, 14,
            1, 2,
            3, 4,
        ]);
        ok!(tape.take::<u8>());
        let table = ok!(List::read(&mut tape));
        assert_eq!(table.count, 2);
        assert_eq!(table.headers[0].tag, 7);
        assert_eq!(table.headers[0].record.value, 0x0102);
        assert_eq!(table.headers[1].tag, 8);
        assert_eq!(table.headers[1].record.value, 0x0304);

        let mut tape = Cursor::new(vec![0, 2, 0, 0]);
        assert!(List::read(&mut tape).is_err());
    }

    #[test]
    fn write() {
        let record = Offset16(Record { value: 0x0102 });
        let table = List {
            version: 1,
            count: 0,
            headers: vec![
                Header {
                    tag: 7,
                    record: record.clone(),
                },
                Header {
                    tag: 8,
                    record: Offset16(Record { value: 0x0304 }),
                },
                Header { tag: 9, record },
            ],
        };
        let bytes = ok!(table.to_bytes());
        #[rustfmt::skip]
        assert_eq!(
            bytes,
            [
                0, 1,
                0, 3,
                0, 7, 0, 16,
                0, 8, 0, 18,
                0, 9, 0, 16,
                1, 2,
                3, 4,
            ],
        );
        let table = ok!(List::read(&mut Cursor::new(bytes)));
        assert_eq!(table.count, 3);
        assert_eq!(table.headers[2].record.value, 0x0102);
    }
}
