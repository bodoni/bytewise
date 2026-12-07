use std::io::Cursor;

use super::{Offset16, Offset24, Offset32};
use crate::graph::{Graph, Read as _};
use crate::tape::Read as _;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn deref() {
    let mut offset = Offset16(1u16);
    *offset += 1;
    assert_eq!(*offset, 2);
    assert_eq!(Offset16::from(2u16), offset);
}

#[test]
fn null() {
    let mut tape = Cursor::new(vec![0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    ok!(tape.take::<u8>());
    assert!(Offset16::<u8>::read(&mut tape, 0, ()).is_err());
    tape.set_position(1);
    assert_eq!(ok!(Option::<Offset16<u8>>::read(&mut tape, 0, ())), None);
    assert_eq!(ok!(Option::<Offset24<u8>>::read(&mut tape, 0, ())), None);
    assert_eq!(ok!(Option::<Offset32<u8>>::read(&mut tape, 0, ())), None);
    assert_eq!(tape.position(), 10);
}

#[test]
fn read() {
    #[rustfmt::skip]
    let mut tape = Cursor::new(vec![
        0xff,
        0, 9,
        0, 0, 10,
        0, 0, 0, 11,
        1, 2, 3,
    ]);
    ok!(tape.take::<u8>());
    assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 1, ())), Offset16(1));
    assert_eq!(ok!(Offset24::<u8>::read(&mut tape, 1, ())), Offset24(2));
    assert_eq!(
        ok!(Option::<Offset32<u8>>::read(&mut tape, 1, ())),
        Some(Offset32(3)),
    );
    assert_eq!(tape.position(), 10);
    assert!(Offset16::<u8>::read(&mut tape, 1, ()).is_err());
}

#[test]
fn write() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&0xffu8));
    ok!(graph.put(&Offset16(2u16)));
    ok!(graph.put(&Some(Offset24(3u8))));
    ok!(graph.put(&None::<Offset32<u8>>));
    ok!(graph.put(&vec![Offset16(4u8), Offset16(4u8)]));
    let root = ok!(graph.close());
    let bytes = ok!(graph.build(root));
    assert_eq!(bytes.len(), 14 + 2 + 1 + 1);
    assert_eq!(bytes[10..12], bytes[12..14]);
    let mut tape = Cursor::new(bytes);
    ok!(tape.take::<u8>());
    assert_eq!(ok!(Offset16::<u16>::read(&mut tape, 0, ())), Offset16(2));
    assert_eq!(
        ok!(Option::<Offset24<u8>>::read(&mut tape, 0, ())),
        Some(Offset24(3)),
    );
    assert_eq!(ok!(Option::<Offset32<u8>>::read(&mut tape, 0, ())), None);
    assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 0, ())), Offset16(4));
    assert_eq!(ok!(Offset16::<u8>::read(&mut tape, 0, ())), Offset16(4));
}
