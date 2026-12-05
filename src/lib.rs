//! Foundation for reading and writing binary data.

#[macro_use]
mod macros;

pub mod graph;
pub mod offset;
pub mod tape;
pub mod value;
pub mod walue;

mod number;

pub use number::{q16, q32, u24};

/// An error.
pub type Error = std::io::Error;

/// An error caused by another error.
///
/// The error is displayed via its description, and the other error is available as its source.
#[derive(Debug)]
pub struct ErrorWithSource {
    pub description: String,
    pub source: Error,
}

/// A result.
pub type Result<T> = std::io::Result<T>;

impl std::fmt::Display for ErrorWithSource {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.description)
    }
}

impl std::error::Error for ErrorWithSource {
    #[inline]
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
