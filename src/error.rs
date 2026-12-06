//! Errors.

/// An error.
pub type Error = std::io::Error;

/// A result.
pub type Result<T> = std::io::Result<T>;

/// An error caused by another error.
///
/// The error is displayed via its description, and the other error is available as its source. The
/// alternate form, `{:#}`, displays the description followed by the other error in the same form.
#[derive(Debug)]
pub struct Context {
    /// The description of the error.
    pub description: String,
    /// The error that caused it.
    pub source: Error,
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
