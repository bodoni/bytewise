//! Foundation for reading and writing binary data.

#[macro_use]
mod macros;

pub mod error;
pub mod graph;
pub mod offset;
pub mod tape;
pub mod value;
pub mod walue;

mod number;

pub use error::{Error, Result};
pub use number::{q16, q32, u24};
