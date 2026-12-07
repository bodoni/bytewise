#[cfg(test)]
mod tests;

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::Size;
use super::layout::Layout;

// Return the objects reachable from the root in the order of placement. Objects are placed in
// blocks, each being an object not attached to any other followed by the objects attached to it,
// recursively. A block is placed once all the blocks referring to it are, closest to the root
// first, with ties broken by the order of closing. This is Kahn's algorithm with a priority queue.
pub fn order(layout: &Layout) -> Vec<usize> {
    let heads = heads(layout);
    let members = members(layout);
    let distances = measure(layout, &heads, &members);
    let mut counts = vec![0; layout.objects.len()];
    for (head, members) in members.iter().enumerate() {
        if distances[head] < u64::MAX {
            for target in targets(layout, &heads, head, members) {
                counts[target] += 1;
            }
        }
    }
    let mut order = Vec::with_capacity(layout.objects.len());
    let mut queue = BinaryHeap::from([Reverse((0, layout.root.0))]);
    while let Some(Reverse((_, head))) = queue.pop() {
        order.extend(members[head].iter().copied());
        for target in targets(layout, &heads, head, &members[head]) {
            counts[target] -= 1;
            if counts[target] == 0 {
                queue.push(Reverse((distances[target], target)));
            }
        }
    }
    order
}

// Append an object followed by the objects attached to it, recursively.
fn expand(layout: &Layout, index: usize, members: &mut Vec<usize>) {
    members.push(index);
    for other in layout.attachments[index].iter().copied() {
        expand(layout, other, members);
    }
}

// Return the head of the block of each object.
fn heads(layout: &Layout) -> Vec<usize> {
    (0..layout.objects.len())
        .map(|mut index| {
            while let Some(other) = layout.attached[index] {
                index = other;
            }
            index
        })
        .collect()
}

// Return the distances of the blocks from the root via Dijkstra's algorithm, indexed by their
// heads. A distance is the sum of the sizes of the blocks and the penalties of the offsets along
// the shortest path, or the maximum if there is no path.
fn measure(layout: &Layout, heads: &[usize], members: &[Vec<usize>]) -> Vec<u64> {
    let sizes = members
        .iter()
        .map(|members| {
            members
                .iter()
                .map(|index| layout.objects[*index].bytes.len() as u64)
                .sum::<u64>()
        })
        .collect::<Vec<_>>();
    let mut distances = vec![u64::MAX; layout.objects.len()];
    distances[layout.root.0] = 0;
    let mut queue = BinaryHeap::from([Reverse((0, layout.root.0))]);
    while let Some(Reverse((distance, head))) = queue.pop() {
        if distance > distances[head] {
            continue;
        }
        for index in members[head].iter().copied() {
            for link in layout.objects[index].links.iter() {
                let target = heads[link.target.0];
                if target == head {
                    continue;
                }
                let distance = distance + sizes[target] + penalty(link.size);
                if distance < distances[target] {
                    distances[target] = distance;
                    queue.push(Reverse((distance, target)));
                }
            }
        }
    }
    distances
}

// Return the objects of the block started by each object, or nothing if the object is attached.
fn members(layout: &Layout) -> Vec<Vec<usize>> {
    (0..layout.objects.len())
        .map(|index| {
            let mut members = vec![];
            if layout.attached[index].is_none() {
                expand(layout, index, &mut members);
            }
            members
        })
        .collect()
}

// Return the distance added by an offset, which is the reach of the narrower offsets, so that
// objects behind wider offsets are placed after those behind narrower ones.
#[inline]
fn penalty(size: Size) -> u64 {
    match size {
        Size::Two => 0,
        Size::Three => 1 << 16,
        Size::Four => 1 << 24,
    }
}

// Return the blocks referred to by the objects of a block, once per offset.
fn targets<'l>(
    layout: &'l Layout,
    heads: &'l [usize],
    head: usize,
    members: &'l [usize],
) -> impl Iterator<Item = usize> + 'l {
    members
        .iter()
        .flat_map(|index| layout.objects[*index].links.iter())
        .map(|link| heads[link.target.0])
        .filter(move |target| *target != head)
}
