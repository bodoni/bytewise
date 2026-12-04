use super::{Graph, Size};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn distance() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, child));
    let parent = ok!(graph.close());
    graph.open();
    ok!(graph.give(&[0xaau8; 100][..]));
    let large = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, large));
    ok!(graph.link(Size::Two, parent));
    let root = ok!(graph.close());
    let bytes = ok!(graph.finish(root));
    assert_eq!(&bytes[..8], [0, 7, 0, 4, 0, 2, 1, 0xaa]);
    assert_eq!(bytes.len(), 107);
}

#[test]
fn errors() {
    let mut graph = Graph::default();
    assert!(graph.give(&1u16).is_err());
    assert!(graph.close().is_err());

    let mut graph = Graph::default();
    graph.open();
    let index = ok!(graph.close());
    graph.open();
    assert!(graph.finish(index).is_err());

    let mut other = Graph::default();
    other.open();
    other.open();
    ok!(other.close());
    let index = ok!(other.close());
    let mut graph = Graph::default();
    graph.open();
    assert!(graph.link(Size::Two, index).is_err());
    assert!(Graph::default().finish(index).is_err());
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
        ok!(graph.finish(root)),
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
    assert_eq!(ok!(graph.finish(root)), [1, 0, 3, 2]);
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
    assert!(graph.finish(root).is_err());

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
    let bytes = ok!(graph.finish(root));
    assert_eq!(&bytes[..5], [0, 5, 0x01, 0x00, 0x04]);
    assert_eq!(bytes[0x10004], 1);
}

#[test]
fn parents() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&1u8));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, child));
    ok!(graph.give(&[0xaau8; 100][..]));
    let large = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, child));
    let small = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, large));
    ok!(graph.link(Size::Two, small));
    let root = ok!(graph.close());
    let bytes = ok!(graph.finish(root));
    assert_eq!(&bytes[..8], [0, 6, 0, 4, 0, 104, 0, 102]);
    assert_eq!(&bytes[107..], [0xaa, 1]);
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
    assert_eq!(ok!(graph.finish(root)), [0, 7, 0, 7, 0, 6, 2, 2, 0, 3, 1]);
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
    assert_eq!(ok!(graph.finish(root)), [2, 0, 0]);
}
#[test]
fn width() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&[0xaau8; 100][..]));
    let large = ok!(graph.close());
    graph.open();
    ok!(graph.give(&1u8));
    let small = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Four, small));
    ok!(graph.link(Size::Two, large));
    let root = ok!(graph.close());
    let bytes = ok!(graph.finish(root));
    assert_eq!(&bytes[..7], [0, 0, 0, 106, 0, 6, 0xaa]);
    assert_eq!(bytes[106], 1);
}
