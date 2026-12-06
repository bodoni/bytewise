use std::io::Cursor;

use super::{Graph, Read, Size};
use crate::error::Overflow;

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn errors() {
    let mut graph = Graph::default();
    assert!(graph.give(&1u16).is_err());
    assert!(graph.close().is_err());

    let mut graph = Graph::default();
    graph.open();
    let index = ok!(graph.close());
    graph.open();
    assert!(graph.build(index).is_err());

    let mut other = Graph::default();
    other.open();
    other.open();
    ok!(other.close());
    let index = ok!(other.close());
    let mut graph = Graph::default();
    graph.open();
    assert!(graph.link(Size::Two, index).is_err());
    assert!(Graph::default().build(index).is_err());
}

#[test]
fn link() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&[0xaau8; 3]));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.give(&1u8));
    ok!(graph.link(Size::Two, child));
    ok!(graph.link(Size::Three, child));
    ok!(graph.link(Size::Four, child));
    ok!(graph.give(&0u16));
    let root = ok!(graph.close());
    assert_eq!(
        ok!(graph.build(root)),
        [1, 0, 12, 0, 0, 12, 0, 0, 0, 12, 0, 0, 0xaa, 0xaa, 0xaa],
    );
}

#[test]
fn nest() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    graph.open();
    ok!(graph.give(&2u8));
    let child = ok!(graph.close());
    ok!(graph.link(Size::Two, child));
    let root = ok!(graph.close());
    assert_eq!(ok!(graph.build(root)), [1, 0, 3, 2]);
}

#[test]
fn overflow() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.give(&vec![0u8; 0xffff][..]));
    ok!(graph.link(Size::Two, child));
    let root = ok!(graph.close());
    let error = graph.build(root).unwrap_err();
    assert_eq!(Overflow::find(&error), Some(&Overflow { size: Size::Two }));
    assert_eq!(
        error.to_string(),
        "found an offset that does not fit into 2 bytes",
    );
    let error: crate::Result<()> = crate::error!(@context error, "found a malformed table");
    let error = error.unwrap_err();
    assert_eq!(Overflow::find(&error), Some(&Overflow { size: Size::Two }));
    assert!(Overflow::find(&std::io::Error::other("found a malformed table")).is_none());

    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.give(&vec![0u8; 0xffff][..]));
    let large = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, large));
    ok!(graph.link(Size::Three, child));
    let root = ok!(graph.close());
    let bytes = ok!(graph.build(root));
    assert_eq!(&bytes[..5], [0, 5, 0x01, 0x00, 0x04]);
    assert_eq!(bytes[0x10004], 1);
}

#[test]
fn read() {
    let mut tape = Cursor::new(vec![1, 2, 3, 4, 5]);
    assert_eq!(ok!(u16::read(&mut tape, 42, ())), 0x0102);
    assert_eq!(ok!(<[u8; 3]>::read(&mut tape, 42, ())), [3, 4, 5]);
}

#[test]
fn share() {
    let mut graph = Graph::default();
    let mut parents = vec![];
    for _ in 0..2 {
        graph.open();
        ok!(graph.give(&1u8));
        let child = ok!(graph.close());
        graph.open();
        ok!(graph.give(&2u8));
        ok!(graph.link(Size::Two, child));
        parents.push(ok!(graph.close()));
    }
    assert_eq!(parents[0], parents[1]);
    graph.open();
    ok!(graph.give(&2u8));
    let other = ok!(graph.close());
    assert_ne!(parents[0], other);
    graph.open();
    ok!(graph.link(Size::Two, parents[0]));
    ok!(graph.link(Size::Two, parents[1]));
    ok!(graph.link(Size::Two, other));
    let root = ok!(graph.close());
    assert_eq!(ok!(graph.build(root)), [0, 7, 0, 7, 0, 6, 2, 2, 0, 3, 1]);
}

#[test]
fn skip() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    ok!(graph.close());
    graph.open();
    ok!(graph.give(&2u8));
    ok!(graph.give(&0u16));
    let root = ok!(graph.close());
    assert_eq!(ok!(graph.build(root)), [2, 0, 0]);
}
