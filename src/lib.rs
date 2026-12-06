//! Foundation for reading and writing binary data.
//!
//! ## Example
//!
//! ```
//! use bytewise::offset::Offset16;
//! use bytewise::value::{Read, Write};
//!
//! macro_rules! ok(($result:expr) => ($result.unwrap()));
//!
//! bytewise::table! {
//!     /// A list of records.
//!     pub struct List {
//!         record_count: u16,
//!         #[count(record_count)]
//!         records: Vec<Record>,
//!     }
//! }
//!
//! bytewise::table! {
//!     /// A record referring to a value.
//!     pub struct Record {
//!         tag: u16,
//!         value: Offset16<Value>,
//!     }
//! }
//!
//! bytewise::table! {
//!     /// A value.
//!     pub struct Value {
//!         data: u32,
//!     }
//! }
//!
//! let list = List {
//!     record_count: 0,
//!     records: vec![
//!         Record { tag: 1, value: Offset16(Value { data: 42 }) },
//!         Record { tag: 2, value: Offset16(Value { data: 42 }) },
//!     ],
//! };
//! let bytes = ok!(list.to_bytes());
//! assert_eq!(bytes, [0, 2, 0, 1, 0, 10, 0, 2, 0, 10, 0, 0, 0, 42]);
//!
//! let list = ok!(List::read(&mut std::io::Cursor::new(bytes)));
//! assert_eq!(list.record_count, 2);
//! assert_eq!(list.records[1].value.data, 42);
//! ```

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
