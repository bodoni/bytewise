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

flags! {
    @define
    pub LenientFlags(u8) {
        0b0000_0001 => is_set,
        0b1111_1110 => is_invalid,
    }
}

flags!(@read @lenient pub LenientFlags(u8));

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
fn error() {
    use std::error::Error as _;
    use std::io::ErrorKind;

    let result: crate::Result<()> = error!("found a malformed {}", "value");
    let error = result.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Other);
    assert_eq!(error.to_string(), "found a malformed value");

    let source = std::io::Error::from(ErrorKind::UnexpectedEof);
    let result: crate::Result<()> = error!(@context source, "found a malformed {}", "value");
    let error = result.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
    assert_eq!(error.to_string(), "found a malformed value");
    assert_eq!(
        format!("{error:#}"),
        "found a malformed value, due to unexpected end of file",
    );
    let source = error.source().unwrap();
    assert_eq!(
        source.downcast_ref::<std::io::Error>().unwrap().kind(),
        ErrorKind::UnexpectedEof,
    );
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
    let flags = ok!(LenientFlags::read(&mut Cursor::new(vec![3])));
    assert!(flags.is_set());
    assert!(flags.is_invalid());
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
