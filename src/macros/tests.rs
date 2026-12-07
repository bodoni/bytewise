use std::io::Cursor;

use crate::offset::Offset16;
use crate::tape::Read as _;
use crate::value::{Read as _, Write as _};

macro_rules! ok(($result:expr) => ($result.unwrap()));

choices! {
    pub enum Open(u8) {
        1 => One,
        _ => Other,
    }
}

choices! {
    pub enum Closed(u8) {
        1 => One,
        2 => Two,
    }
}

choices! {
    pub enum Named(u8) {
        1 => One("one"),
    }
}

flags! {
    pub struct Flags(u8) {
        0b0000_0001 => is_set,
        0b1111_1110 => is_invalid,
    }
}

flags! {
    @define
    pub struct LenientFlags(u8) {
        0b0000_0001 => is_set,
        0b1111_1110 => is_invalid,
    }
}

flags!(@read @lenient pub struct LenientFlags(u8));

table! {
    @read
    pub struct Closures {
        value_count: u16,

        values: Vec<u8> |this, tape| {
            tape.take_given(this.value_count as usize)
        },

        base: u64 |_, _, base| {
            Ok(base)
        },
    }
}

table! {
    #[given(flags: u8)]
    pub struct Conditional {
        #[if(|_| flags & 1 > 0)]
        first: u16,
        #[if(|_| flags & 2 > 0)]
        second: u16,
    }
}

table! {
    pub struct Given {
        flags: u8,
        set_count: u16,
        #[count(set_count)]
        #[given(|this| this.flags)]
        sets: Vec<Offset16<Set>>,
    }
}

table! {
    pub struct Header {
        tag: u16,
        record: Offset16<Record>,
    }
}

table! {
    pub struct Kinds {
        open: Open,
        closed: Closed,
        named: Named,
        flags: Flags,
    }
}

table! {
    pub struct List {
        version: u16 = 1,
        header_count: u16,
        #[count(header_count)]
        headers: Vec<Header>,
    }
}

table! {
    pub struct Record {
        value: u16,
    }
}

table! {
    pub struct Sequence {
        value_count: u8,
        #[count(value_count - 1)]
        values: Vec<u8>,
    }
}

table! {
    #[given(flags: u8)]
    pub struct Set {
        value_count: u16,
        #[count(value_count)]
        #[given(|_| flags)]
        values: Vec<Value>,
    }
}

table! {
    pub struct Small {
        value_count: u8,
        #[count(value_count)]
        values: Vec<u8>,
    }
}

table! {
    pub struct Versioned {
        version: u16,
        #[if(|this| this.version >= 2)]
        extra: u16,
        last: u8,
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Value(Option<u16>);

impl crate::graph::Read<u8> for Value {
    fn read<T: crate::tape::Read>(tape: &mut T, _: u64, flags: u8) -> crate::Result<Self> {
        Ok(Self(if flags & 1 > 0 {
            Some(tape.take()?)
        } else {
            None
        }))
    }
}

impl crate::graph::Write<u8> for Value {
    fn write(&self, graph: &mut crate::graph::Graph, flags: u8) -> crate::Result<()> {
        if flags & 1 > 0 {
            graph.give(&self.0.unwrap_or(0))?;
        }
        Ok(())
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
fn condition() {
    let table = ok!(Versioned::read(&mut Cursor::new(vec![0, 1, 7])));
    assert_eq!((table.version, table.extra, table.last), (1, 0, 7));
    let table = ok!(Versioned::read(&mut Cursor::new(vec![0, 2, 0, 5, 7])));
    assert_eq!((table.version, table.extra, table.last), (2, 5, 7));
    assert_eq!(ok!(table.to_bytes()), [0, 2, 0, 5, 7]);
    let table = Versioned {
        version: 1,
        extra: 5,
        last: 7,
    };
    assert_eq!(ok!(table.to_bytes()), [0, 1, 7]);

    let table: Conditional = ok!(Cursor::new(vec![0, 2]).take_given(2));
    assert_eq!((table.first, table.second), (0, 2));
    assert_eq!(ok!(crate::walue::Write::to_bytes(&table, 2)), [0, 2]);
    assert_eq!(ok!(crate::walue::Write::to_bytes(&table, 3)), [0, 0, 0, 2]);
    assert_eq!(ok!(crate::graph::Write::to_bytes(&table, 0)), []);
}

#[test]
fn count() {
    let table = Small {
        value_count: 0,
        values: vec![1, 2],
    };
    assert_eq!(ok!(table.to_bytes()), [2, 1, 2]);
    let table = Small {
        value_count: 0,
        values: vec![0; 256],
    };
    assert!(table.to_bytes().is_err());

    let table = ok!(Sequence::read(&mut Cursor::new(vec![3, 1, 2])));
    assert_eq!(table.values, [1, 2]);
    assert_eq!(ok!(table.to_bytes()), [3, 1, 2]);
    let table = ok!(Sequence::read(&mut Cursor::new(vec![1])));
    assert!(table.values.is_empty());
    assert!(Sequence::read(&mut Cursor::new(vec![0])).is_err());
    let table = Sequence {
        value_count: 0,
        values: vec![0; 255],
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
fn given() {
    let set = Offset16(Set {
        value_count: 0,
        values: vec![Value(Some(7))],
    });
    let table = Given {
        flags: 1,
        set_count: 0,
        sets: vec![set.clone(), set],
    };
    let bytes = ok!(table.to_bytes());
    assert_eq!(bytes, [1, 0, 2, 0, 7, 0, 7, 0, 1, 0, 7]);
    let table = ok!(Given::read(&mut Cursor::new(bytes)));
    assert_eq!(table.sets[1].values, [Value(Some(7))]);

    let table = Given {
        flags: 0,
        set_count: 0,
        sets: vec![Offset16(Set {
            value_count: 0,
            values: vec![Value(None)],
        })],
    };
    let bytes = ok!(table.to_bytes());
    assert_eq!(bytes, [0, 0, 1, 0, 5, 0, 1]);
    let table = ok!(Given::read(&mut Cursor::new(bytes)));
    assert_eq!(table.sets[0].values, [Value(None)]);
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
    assert_eq!(table.header_count, 2);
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
        header_count: 0,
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
    assert_eq!(table.header_count, 3);
    assert_eq!(table.headers[2].record.value, 0x0102);
}
