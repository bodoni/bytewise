use crate::graph::{Graph, Size};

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
