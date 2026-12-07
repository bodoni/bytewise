//! Errors.

/// An error.
pub type Error = std::io::Error;

/// A result.
pub type Result<T> = std::io::Result<T>;

/// An error caused by another error.
///
/// It is displayed as its description, or with `{:#}` as its description followed by its source.
#[derive(Debug)]
pub struct Context {
    /// The description of the error.
    pub description: String,
    /// The error that caused it.
    pub source: Error,
}

/// An error due to an offset that does not fit.
///
/// Building a graph fails with this error, wrapped into [`Error`], when an offset cannot reach its
/// target. The graph can then be restructured, such as by turning lookups into extension lookups,
/// and built again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Overflow {
    /// The size of the offset.
    pub size: crate::graph::Size,
}

impl std::fmt::Display for Context {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if formatter.alternate() {
            write!(formatter, "{}, due to {:#}", self.description, self.source)
        } else {
            formatter.write_str(&self.description)
        }
    }
}

impl std::error::Error for Context {
    #[inline]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

impl Overflow {
    /// Return the overflow an error is due to if any.
    pub fn find(error: &Error) -> Option<&Self> {
        // Descend via the wrapped errors, since the source of a wrapper skips the wrapped one.
        let mut error = inner(error);
        while let Some(value) = error {
            if let Some(value) = value.downcast_ref::<Self>() {
                return Some(value);
            }
            error = match value.downcast_ref::<Error>() {
                Some(value) => inner(value),
                _ => value.source(),
            };
        }
        None
    }
}

impl std::fmt::Display for Overflow {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "found an offset that does not fit into {} bytes",
            self.size.count(),
        )
    }
}

impl std::error::Error for Overflow {}

fn inner(error: &Error) -> Option<&(dyn std::error::Error + 'static)> {
    error
        .get_ref()
        .map(|error| error as &(dyn std::error::Error + 'static))
}
