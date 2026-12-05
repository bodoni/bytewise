use crate::graph::{Graph, Size};

macro_rules! ok(($result:expr) => ($result.unwrap()));

#[test]
fn shared() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&0xbbu8));
    let shared = ok!(graph.close());
    let mut parents = vec![];
    for value in [0xaau8, 0xcc] {
        graph.open();
        ok!(graph.link(Size::Two, shared));
        ok!(graph.give(&vec![value; 65000][..]));
        parents.push(ok!(graph.close()));
    }
    graph.open();
    ok!(graph.link(Size::Two, parents[0]));
    ok!(graph.link(Size::Two, parents[1]));
    let root = ok!(graph.close());
    let bytes = ok!(graph.build(root));
    assert_eq!(bytes.len(), 4 + 2 * 65002 + 2);
    for index in 0..2 {
        let parent = read(&bytes, 2 * index);
        assert_eq!(bytes[parent + 2], [0xaa, 0xcc][index]);
        assert_eq!(bytes[parent + read(&bytes, parent)], 0xbb);
    }
}

#[test]
fn single() {
    let mut graph = Graph::default();
    graph.open();
    ok!(graph.give(&vec![0xbbu8; 0x9000][..]));
    let child = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, child));
    ok!(graph.give(&vec![0xaau8; 0x7ff0][..]));
    let parent = ok!(graph.close());
    graph.open();
    ok!(graph.give(&vec![0xccu8; 0x8100][..]));
    let other = ok!(graph.close());
    graph.open();
    ok!(graph.link(Size::Two, parent));
    ok!(graph.link(Size::Two, other));
    let root = ok!(graph.close());
    let bytes = ok!(graph.build(root));
    assert_eq!(bytes.len(), 4 + 0x7ff2 + 0x8100 + 0x9000);
    let parent = read(&bytes, 0);
    assert_eq!(bytes[parent + 2], 0xaa);
    assert_eq!(bytes[parent + read(&bytes, parent)], 0xbb);
    assert_eq!(bytes[read(&bytes, 2)], 0xcc);
}

fn read(bytes: &[u8], position: usize) -> usize {
    u16::from_be_bytes([bytes[position], bytes[position + 1]]) as usize
}
