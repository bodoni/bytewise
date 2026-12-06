# Bytewise [![Package][package-img]][package-url] [![Documentation][documentation-img]][documentation-url] [![Build][build-img]][build-url]

The package provides a foundation for reading and writing binary data.

## Example

```rust
use bytewise::offset::Offset16;
use bytewise::value::{Read, Write};

macro_rules! ok(($result:expr) => ($result.unwrap()));

bytewise::table! {
    /// A list of records.
    pub struct List {
        record_count: u16,
        #[count(record_count)]
        records: Vec<Record>,
    }
}

bytewise::table! {
    /// A record referring to a value.
    pub struct Record {
        tag: u16,
        value: Offset16<Value>,
    }
}

bytewise::table! {
    /// A value.
    pub struct Value {
        data: u32,
    }
}

let list = List {
    record_count: 0,
    records: vec![
        Record { tag: 1, value: Offset16(Value { data: 42 }) },
        Record { tag: 2, value: Offset16(Value { data: 42 }) },
    ],
};
let bytes = ok!(list.to_bytes());
assert_eq!(bytes, [0, 2, 0, 1, 0, 10, 0, 2, 0, 10, 0, 0, 0, 42]);

let list = ok!(List::read(&mut std::io::Cursor::new(bytes)));
assert_eq!(list.record_count, 2);
assert_eq!(list.records[1].value.data, 42);
```

## Contribution

Your contribution is highly appreciated. Do not hesitate to open an issue or a
pull request. Note that any contribution submitted for inclusion in the project
will be licensed according to the terms given in [LICENSE.md](LICENSE.md).

[build-img]: https://github.com/bodoni/bytewise/workflows/build/badge.svg
[build-url]: https://github.com/bodoni/bytewise/actions/workflows/build.yml
[documentation-img]: https://docs.rs/bytewise/badge.svg
[documentation-url]: https://docs.rs/bytewise
[package-img]: https://img.shields.io/crates/v/bytewise.svg
[package-url]: https://crates.io/crates/bytewise
