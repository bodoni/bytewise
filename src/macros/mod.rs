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

/// Implement dereferencing to a field.
///
/// `dereference! { Type::field => Target }` implements `Deref` and `DerefMut`, and the `@immutable`
/// form only `Deref`. The type can have a single generic parameter or lifetime.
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
    (@context $error:ident, $($argument:tt)*) => ({
        let kind = std::io::Error::kind(&$error);
        Err(
            std::io::Error::new(
                kind,
                $crate::error::Context {
                    description: format!($($argument)*),
                    source: $error,
                },
            )
        )
    });
    ($($argument:tt)*) => (
        Err(std::io::Error::other(format!($($argument)*)))
    );
}

/// Implement flags.
#[macro_export]
macro_rules! flags {
    ($(#[$attribute:meta])* pub $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $crate::flags!(@define $(#[$attribute])* pub $name($type) { $($value => $variant,)* });
        $crate::flags!(@read pub $name($type));
        $crate::flags!(@write pub $name($type));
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
    (@read @lenient pub $name:ident($type:ty)) => (
        impl $crate::value::Read for $name {
            #[inline]
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                Ok($name(tape.take::<$type>()?))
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

/// Implement reading and writing via graphs.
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

#[doc(hidden)]
#[macro_export]
macro_rules! jump_take {
    (@unwrap $tape:ident, $position:ident, $offset:expr) => ({
        $tape.jump($position + $offset as u64)?;
        $tape.take()?
    });
    (@unwrap $tape:ident, $position:ident, $count:expr, $offsets:expr) => (
        jump_take!(@unwrap $tape, $position, $count, i => $offsets[i])
    );
    (@unwrap $tape:ident, $position:ident, $count:expr, $i:ident => $iterator:expr) => ({
        let mut values = Vec::with_capacity($count as usize);
        for $i in 0..($count as usize) {
            $tape.jump($position + $iterator as u64)?;
            values.push($tape.take()?);
        }
        values
    });
    ($tape:ident, $position:ident, $offset:expr) => (
        Ok(jump_take!(@unwrap $tape, $position, $offset))
    );
    ($tape:ident, $position:ident, $count:expr, $offsets:expr) => (
        Ok(jump_take!(@unwrap $tape, $position, $count, i => $offsets[i]))
    );
    ($tape:ident, $position:ident, $count:expr, $i:ident => $iterator:expr) => (
        Ok(jump_take!(@unwrap $tape, $position, $count, $i => $iterator))
    );
}

#[doc(hidden)]
#[macro_export]
macro_rules! jump_take_given {
    (@unwrap $tape:ident, $position:ident, $offset:expr, $parameter:expr) => ({
        $tape.jump($position + $offset as u64)?;
        $tape.take_given($parameter)?
    });
    (@unwrap $tape:ident, $position:ident, $count:expr, $offsets:expr, $parameter:expr) => (
        jump_take_given!(@unwrap $tape, $position, $count, i => $offsets[i], $parameter)
    );
    (@unwrap $tape:ident, $position:ident, $count:expr, $i:ident => $iterator:expr,
     $parameter:expr) => ({
        let mut values = Vec::with_capacity($count as usize);
        for $i in 0..($count as usize) {
            $tape.jump($position + $iterator as u64)?;
            values.push($tape.take_given($parameter)?);
        }
        values
    });
    ($tape:ident, $position:ident, $offset:expr, $parameter:expr) => (
        Ok(jump_take_given!(@unwrap $tape, $position, $offset, $parameter))
    );
    ($tape:ident, $position:ident, $count:expr, $offsets:expr, $parameter:expr) => (
        Ok(jump_take_given!(@unwrap $tape, $position, $count, i => $offsets[i], $parameter))
    );
}

#[doc(hidden)]
#[macro_export]
macro_rules! jump_take_maybe {
    (@unwrap $tape:ident, $position:ident, $offset:expr) => (
        if $offset > 0 {
            $tape.jump($position + $offset as u64)?;
            Some($tape.take()?)
        } else {
            None
        }
    );
    (@unwrap $tape:ident, $position:ident, $count:expr, $i:ident => $iterator:expr) => ({
        let mut values = Vec::with_capacity($count as usize);
        for $i in 0..($count as usize) {
            if $iterator > 0 {
                $tape.jump($position + $iterator as u64)?;
                values.push(Some($tape.take()?));
            } else {
                values.push(None);
            }
        }
        values
    });
    ($tape:ident, $position:ident, $offset:expr) => (
        Ok(jump_take_maybe!(@unwrap $tape, $position, $offset))
    );
    ($tape:ident, $position:ident, $count:expr, $offsets:expr) => (
        Ok(jump_take_maybe!(@unwrap $tape, $position, $count, i => $offsets[i]))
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
        $crate::table! {
            @define
            $(#[$attribute])* pub $name { $($field ($($type)+),)* }
        }
        $crate::table! {
            @internal @read
            pub $name {
                $($field ($($type)+) [$($count)?] [$($value)?] $(|$($argument),+| $body)?,)*
            }
        }
        $crate::table! {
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
        $crate::table! {
            @define
            $(#[$attribute])* pub $name { $($field ($($type)+),)* }
        }
        $crate::table! {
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
                    table.$field = $crate::table!(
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
                $($crate::table!(@internal @count $name, $field [$($count)?]);)*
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
mod tests;
