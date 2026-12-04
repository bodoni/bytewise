use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{Index, Object, Size};

#[cfg(test)]
mod tests;

// Return the indices of the objects reachable from the root in the order of placement. An object
// is placed once all the objects referring to it are, and among those that can be placed, the
// one closest to the root is placed first, with ties broken by the order of closing.
pub fn order(objects: &[Object], root: Index) -> Vec<usize> {
    let distances = measure(objects, root);
    let mut counts = vec![0; objects.len()];
    for (index, object) in objects.iter().enumerate() {
        if distances[index] < u64::MAX {
            for link in object.links.iter() {
                counts[link.target.0] += 1;
            }
        }
    }
    let mut order = Vec::with_capacity(objects.len());
    let mut queue = BinaryHeap::from([Reverse((0, root.0))]);
    while let Some(Reverse((_, index))) = queue.pop() {
        order.push(index);
        for link in objects[index].links.iter() {
            let target = link.target.0;
            counts[target] -= 1;
            if counts[target] == 0 {
                queue.push(Reverse((distances[target], target)));
            }
        }
    }
    order
}

// Return the distances of the objects from the root, which are the smallest sums of the sizes of
// the objects and the penalties of the offsets along the paths from the root, with the maximum
// for the objects that are not reachable.
fn measure(objects: &[Object], root: Index) -> Vec<u64> {
    let mut distances = vec![u64::MAX; objects.len()];
    distances[root.0] = 0;
    let mut queue = BinaryHeap::from([Reverse((0, root.0))]);
    while let Some(Reverse((distance, index))) = queue.pop() {
        if distance > distances[index] {
            continue;
        }
        for link in objects[index].links.iter() {
            let target = link.target.0;
            let distance = distance + objects[target].bytes.len() as u64 + penalty(link.size);
            if distance < distances[target] {
                distances[target] = distance;
                queue.push(Reverse((distance, target)));
            }
        }
    }
    distances
}

// Return the distance added when following an offset of a size, which is the reach of the
// narrower offsets, so that objects behind wider offsets are placed after those behind
// narrower ones whenever the latter fit.
#[inline]
fn penalty(size: Size) -> u64 {
    match size {
        Size::Two => 0,
        Size::Three => 1 << 16,
        Size::Four => 1 << 24,
    }
}
