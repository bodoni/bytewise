/// Implement choices.
#[macro_export]
macro_rules! choices {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident($type:ty) {
        $($value:literal => $variant:ident,)*
        _ => $other:ident,
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        $visibility enum $name {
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
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        $visibility enum $name {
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
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident($type:ty) {
        $($value:expr => $variant:ident($string:expr),)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
        $visibility enum $name {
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
    ($(#[$attribute:meta])* $visibility:vis struct $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $crate::flags! {
            @define
            $(#[$attribute])* $visibility struct $name($type) { $($value => $variant,)* }
        }
        $crate::flags!(@read $visibility struct $name($type));
        $crate::flags!(@write $visibility struct $name($type));
    );
    (@define $(#[$attribute:meta])* $visibility:vis struct $name:ident($type:ty) {
        $($value:expr => $variant:ident,)*
    }) => (
        $(#[$attribute])*
        #[derive(Clone, Copy, Default, Eq, PartialEq)]
        $visibility struct $name(pub $type);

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
    (@read $visibility:vis struct $name:ident($type:ty)) => (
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
    (@read @lenient $visibility:vis struct $name:ident($type:ty)) => (
        impl $crate::value::Read for $name {
            #[inline]
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                Ok($name(tape.take::<$type>()?))
            }
        }

        $crate::graph! { @read $name }
    );
    (@write $visibility:vis struct $name:ident($type:ty)) => (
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
            fn read<T: $crate::tape::Read>(tape: &mut T, _: u64, _: ()) -> $crate::Result<Self> {
                tape.take()
            }
        }
    )+);
    (@write $($type:ty),+ $(,)?) => ($(
        impl $crate::graph::Write for $type {
            #[inline]
            fn write(&self, graph: &mut $crate::graph::Graph, _: ()) -> $crate::Result<()> {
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
/// and `@define` to being defined. Fields are read and written in order. A field annotated with
/// `#[count(count)]` is an array whose length is given by the field `count`, which is written as
/// the length of the array, and `#[count(count - 1)]` is one whose length is less than the count
/// by the given number, which is written as the length of the array plus the number. A field
/// followed by `= value` is a constant checked when read. A field annotated with `#[given(|this|
/// parameter)]` is read and written given a parameter, computed from the table read so far or
/// being written. A field annotated with `#[if(|this| condition)]` is read and written only if the
/// condition holds and takes its default value otherwise, where the condition is evaluated on the
/// table read so far or being written; a field takes at most one of `given` and `if`, and the
/// annotations go in the order `count`, `given`, and `if`. A table annotated with `#[given(name:
/// Type)]`, which is to come before its other attributes, is itself read and written given a
/// parameter, which its fields can refer to by the name. A field followed by a closure is read via
/// the closure, which receives the table read so far, the tape, and optionally the base, and is
/// written as it is, so tables whose closures do not mirror writing are to be marked `@read`.
/// Likewise, offsets stored as integers rather than via the types in `offset` are written as they
/// are, which leaves them stale once the layout changes, so tables with such fields are to be
/// marked `@read` too.
#[macro_export]
macro_rules! table {
    (
        @define
        $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($fields:tt)* }
    ) => (
        $crate::table! {
            @internal @parse [define] [] [$(#[$attribute])*] [$visibility] $name { $($fields)* }
        }
    );
    (
        @read
        #[given($parameter:ident: $parameter_type:ty)]
        $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($fields:tt)* }
    ) => (
        $crate::table! {
            @internal @parse [define read] [|$parameter: $parameter_type|]
            [$(#[$attribute])*] [$visibility] $name { $($fields)* }
        }
    );
    (
        @read
        $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($fields:tt)* }
    ) => (
        $crate::table! {
            @internal @parse [define read] []
            [$(#[$attribute])*] [$visibility] $name { $($fields)* }
        }
    );
    (
        #[given($parameter:ident: $parameter_type:ty)]
        $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($fields:tt)* }
    ) => (
        $crate::table! {
            @internal @parse [define read write] [|$parameter: $parameter_type|]
            [$(#[$attribute])*] [$visibility] $name { $($fields)* }
        }
    );
    (
        $(#[$attribute:meta])* $visibility:vis struct $name:ident { $($fields:tt)* }
    ) => (
        $crate::table! {
            @internal @parse [define read write] []
            [$(#[$attribute])*] [$visibility] $name { $($fields)* }
        }
    );

    (@internal @parse [$($mode:ident)*] $parameter:tt $attributes:tt $visibility:tt $name:ident {
        $(
            $(#[count($count:ident $(- $difference:literal)?)])?
            $(#[given(|$given:tt| $argument:expr)])?
            $(#[if(|$binding:tt| $condition:expr)])?
            $field:ident: $type:ty $(|$($closure:tt),+| $body:block)? $(= $value:expr)?
        ),* $(,)?
    }) => (
        $crate::table! {
            @internal @emit [$($mode)*] [
                $parameter $attributes $visibility $name {
                    $(
                        $field ($type) [$($count $(- $difference)?)?] [$($value)?]
                        [$(given |$given| $argument)? $(if |$binding| $condition)?]
                        $(|$($closure),+| $body)?,
                    )*
                }
            ]
        }
    );
    (@internal @emit [] $table:tt) => ();
    (@internal @emit [$mode:ident $($modes:ident)*] $table:tt) => (
        $crate::table! { @internal @$mode $table }
        $crate::table! { @internal @emit [$($modes)*] $table }
    );

    (@internal @define [$parameter:tt [$(#[$attribute:meta])*] [$visibility:vis] $name:ident {
        $(
            $field:ident ($type:ty) [$($count:tt)*] [$($value:tt)?] [$($annotation:tt)*]
            $(|$($closure:tt),+| $body:block)?,
        )*
    }]) => (
        $(#[$attribute])*
        #[derive(Clone, Debug, Default)]
        $visibility struct $name { $(pub $field: $type,)* }
    );

    (@internal @read [[] $attributes:tt $visibility:tt $name:ident { $($fields:tt)* }]) => (
        impl $crate::graph::Read for $name {
            fn read<T: $crate::tape::Read>(tape: &mut T, base: u64, _: ()) -> $crate::Result<Self> {
                $crate::table!(@internal @read @fields $name, tape, base { $($fields)* })
            }
        }

        impl $crate::value::Read for $name {
            #[inline]
            fn read<T: $crate::tape::Read>(tape: &mut T) -> $crate::Result<Self> {
                let base = tape.position()?;
                $crate::graph::Read::read(tape, base, ())
            }
        }
    );
    (@internal @read [
        [|$parameter:ident: $parameter_type:ty|] $attributes:tt $visibility:tt $name:ident {
            $($fields:tt)*
        }
    ]) => (
        impl $crate::graph::Read<$parameter_type> for $name {
            fn read<T: $crate::tape::Read>(
                tape: &mut T,
                base: u64,
                $parameter: $parameter_type,
            ) -> $crate::Result<Self> {
                $crate::table!(@internal @read @fields $name, tape, base { $($fields)* })
            }
        }

        impl $crate::walue::Read<$parameter_type> for $name {
            #[inline]
            fn read<T: $crate::tape::Read>(
                tape: &mut T,
                $parameter: $parameter_type,
            ) -> $crate::Result<Self> {
                let base = tape.position()?;
                $crate::graph::Read::read(tape, base, $parameter)
            }
        }
    );
    (@internal @read @fields $name:ident, $tape:ident, $base:ident {
        $(
            $field:ident ($type:ty) [$($count:ident $(- $difference:literal)?)?] [$($value:expr)?]
            [$($keyword:ident |$binding:tt| $expression:tt)?] $(|$($closure:tt),+| $body:block)?,
        )*
    }) => ({
        let mut table: $name = $name::default();
        $(
            table.$field = $crate::table!(
                @internal @read @field $name, table.$field, $tape, $base
                [$type] [$($count $(- $difference)?)?] [$($value)?] [$($keyword |$binding| $expression)?]
                $(|$($closure),+| $body)?
            );
        )*
        Ok(table)
    });
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [$($count:ident $(- $difference:literal)?)?] [$($value:expr)?] [if |$binding:tt| $condition:tt]
     $(|$($closure:tt),+| $body:block)?) => ({
        let condition = {
            let $binding = &$this;
            $condition
        };
        if condition {
            $crate::table!(
                @internal @read @field $name, $this.$field, $tape, $base
                [$type] [$($count $(- $difference)?)?] [$($value)?] [] $(|$($closure),+| $body)?
            )
        } else {
            Default::default()
        }
    });
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] []) => (
        $crate::graph::Read::read($tape, $base, ())?
    );
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] [given |$given:tt| $argument:tt]) => ({
        let $given = &$this;
        $crate::graph::Read::read($tape, $base, $argument)?
    });
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [$count:ident $(- $difference:literal)?] []
     [$(given |$given:tt| $argument:tt)?]) => ({
        let difference: usize = $crate::table!(@internal @difference $($difference)?);
        let count = usize::try_from($this.$count).ok();
        let count = match count.and_then(|count| count.checked_sub(difference)) {
            Some(count) => count,
            _ => $crate::raise!(
                concat!(
                    "found a malformed field ",
                    module_path!(), "::", stringify!($name), "::", stringify!($count),
                ),
            ),
        };
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push($crate::table!(
                @internal @read @element $this, $tape, $base [$(given |$given| $argument)?]
            ));
        }
        values
    });
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [$value:expr] []) => ({
        let value: $type = $crate::graph::Read::read($tape, $base, ())?;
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
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] [] |$this_:tt, $tape_:tt| $body:block) => ({
        #[inline]
        fn read<T: $crate::tape::Read>(
            $this_: &$name,
            $tape_: &mut T,
        ) -> $crate::Result<$type> $body
        read(&$this, $tape)?
    });
    (@internal @read @field $name:ident, $this:ident . $field:ident, $tape:ident, $base:ident
     [$type:ty] [] [] [] |$this_:tt, $tape_:tt, $base_:tt| $body:block) => ({
        #[inline]
        fn read<T: $crate::tape::Read>(
            $this_: &$name,
            $tape_: &mut T,
            $base_: u64,
        ) -> $crate::Result<$type> $body
        read(&$this, $tape, $base)?
    });
    (@internal @read @element $this:ident, $tape:ident, $base:ident []) => (
        $crate::graph::Read::read($tape, $base, ())?
    );
    (@internal @read @element $this:ident, $tape:ident, $base:ident
     [given |$given:tt| $argument:tt]) => ({
        let $given = &$this;
        $crate::graph::Read::read($tape, $base, $argument)?
    });

    (@internal @write [[] $attributes:tt $visibility:tt $name:ident { $($fields:tt)* }]) => (
        impl $crate::graph::Write for $name {
            fn write(&self, graph: &mut $crate::graph::Graph, _: ()) -> $crate::Result<()> {
                $crate::table!(@internal @write @fields $name, self, graph { $($fields)* })
            }
        }

        impl $crate::value::Write for $name {
            #[inline]
            fn write<T: $crate::tape::Write>(&self, tape: &mut T) -> $crate::Result<()> {
                tape.give_bytes(&$crate::graph::Write::to_bytes(self, ())?)
            }
        }
    );
    (@internal @write [
        [|$parameter:ident: $parameter_type:ty|] $attributes:tt $visibility:tt $name:ident {
            $($fields:tt)*
        }
    ]) => (
        impl $crate::graph::Write<$parameter_type> for $name {
            fn write(
                &self,
                graph: &mut $crate::graph::Graph,
                $parameter: $parameter_type,
            ) -> $crate::Result<()> {
                $crate::table!(@internal @write @fields $name, self, graph { $($fields)* })
            }
        }

        impl $crate::walue::Write<$parameter_type> for $name {
            #[inline]
            fn write<T: $crate::tape::Write>(
                &self,
                tape: &mut T,
                $parameter: $parameter_type,
            ) -> $crate::Result<()> {
                tape.give_bytes(&$crate::graph::Write::to_bytes(self, $parameter)?)
            }
        }
    );
    (@internal @write @fields $name:ident, $this:ident, $graph:ident {
        $(
            $field:ident ($type:ty) [$($count:ident $(- $difference:literal)?)?] [$($value:tt)?]
            [$($keyword:ident |$binding:tt| $expression:tt)?] $(|$($closure:tt),+| $body:block)?,
        )*
    }) => ({
        $(let $field = &$this.$field;)*
        $(
            $crate::table!(
                @internal @write @count $name, $field [$($count $(- $difference)?)?]
            );
        )*
        $(
            $crate::table!(
                @internal @write @field $this, $graph, $field [$($keyword |$binding| $expression)?]
            );
        )*
        Ok(())
    });
    (@internal @write @field $this:ident, $graph:ident, $field:ident []) => (
        $crate::graph::Write::write($field, $graph, ())?;
    );
    (@internal @write @field $this:ident, $graph:ident, $field:ident
     [given |$given:tt| $argument:tt]) => ({
        let $given = $this;
        $crate::graph::Write::write($field, $graph, $argument)?;
    });
    (@internal @write @field $this:ident, $graph:ident, $field:ident
     [if |$binding:tt| $condition:tt]) => ({
        let $binding = $this;
        if $condition {
            $crate::graph::Write::write($field, $graph, ())?;
        }
    });
    (@internal @difference) => (0);
    (@internal @difference $difference:literal) => ($difference);
    (@internal @write @count $name:ident, $field:ident []) => ();
    (@internal @write @count $name:ident, $field:ident
     [$count:ident $(- $difference:literal)?]) => (
        let $count = &{
            #[inline]
            fn convert<T: TryFrom<usize>>(_: &T, value: usize) -> Option<T> {
                T::try_from(value).ok()
            }

            let difference: usize = $crate::table!(@internal @difference $($difference)?);
            let length = $field.len().checked_add(difference);
            match length.and_then(|length| convert($count, length)) {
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
