#[cfg(test)]
mod tests;

use std::collections::HashMap;

use super::{Index, Link, Object};
use crate::Result;

// Objects to be placed, where the objects attached to an object follow it in the order of
// attachment.
#[derive(Debug)]
pub struct Layout {
    pub objects: Vec<Object>,
    pub root: Index,
    // The objects attached to each object.
    pub attachments: Vec<Vec<usize>>,
    // The object each object is attached to.
    pub attached: Vec<Option<usize>>,
}

impl Layout {
    pub fn new(objects: Vec<Object>, root: Index) -> Self {
        let count = objects.len();
        Self {
            objects,
            root,
            attachments: vec![vec![]; count],
            attached: vec![None; count],
        }
    }

    // Return the positions of the objects placed in the order given.
    pub fn place(&self, order: &[usize]) -> Vec<Option<usize>> {
        let mut positions = vec![None; self.objects.len()];
        let mut position = 0;
        for index in order.iter().copied() {
            positions[index] = Some(position);
            position += self.objects[index].bytes.len();
        }
        positions
    }

    // Return the links whose offsets do not fit, in the order of placement.
    pub fn overflows(&self, order: &[usize], positions: &[Option<usize>]) -> Vec<(usize, usize)> {
        order
            .iter()
            .copied()
            .flat_map(|index| {
                self.objects[index]
                    .links
                    .iter()
                    .enumerate()
                    .filter(move |(_, link)| offset(positions, index, link).is_none())
                    .map(move |(link, _)| (index, link))
            })
            .collect()
    }

    // Attach the targets of links to the objects holding them. A target that is attached
    // elsewhere or shared is copied first, and the copy replaces it in the links of the object.
    // A target that is already attached to the object cannot be brought any closer.
    pub fn attach(&mut self, links: &[(usize, usize)]) -> Result<()> {
        // The targets attached now are skipped when referred to once more by the same objects.
        let count = self.objects.len();
        let mut fresh = vec![false; count];
        // The objects referring to each object among those reachable, with their numbers of
        // links, which is kept up to date as links are redirected to copies.
        let mut referrers = self.referrers();
        for (object, link) in links.iter().copied() {
            let Link { size, target, .. } = self.objects[object].links[link];
            let mut target = target.0;
            if self.attached[target] == Some(object) {
                if fresh.get(target).copied().unwrap_or(true) {
                    continue;
                }
                return Err(crate::Error::other(crate::error::Overflow { size }));
            }
            let shared = self.attached[target].is_some()
                || referrers[target].keys().any(|other| *other != object);
            if shared {
                self.objects.push(self.objects[target].clone());
                self.attachments.push(vec![]);
                self.attached.push(None);
                let copy = self.objects.len() - 1;
                for link in self.objects[object].links.iter_mut() {
                    if link.target.0 == target {
                        link.target = Index(copy);
                    }
                }
                // The copy refers to what the original does.
                let mut targets = HashMap::<usize, usize>::new();
                for link in self.objects[copy].links.iter() {
                    *targets.entry(link.target.0).or_default() += 1;
                }
                for (other, count) in targets {
                    referrers[other].insert(copy, count);
                }
                let count = referrers[target].remove(&object).unwrap_or(0);
                referrers.push(HashMap::from([(object, count)]));
                self.release(&mut referrers, target);
                target = copy;
            }
            self.attachments[object].push(target);
            self.attached[target] = Some(object);
            if let Some(value) = fresh.get_mut(target) {
                *value = true;
            }
        }
        Ok(())
    }

    // Return the bytes of the objects placed in the order given, with the offsets filled in.
    pub fn write(&self, order: &[usize], positions: &[Option<usize>]) -> Vec<u8> {
        let mut bytes = vec![];
        for index in order.iter().copied() {
            let start = bytes.len();
            bytes.extend_from_slice(&self.objects[index].bytes);
            for link in self.objects[index].links.iter() {
                if let Some(offset) = offset(positions, index, link) {
                    let count = link.size.count();
                    let position = start + link.position;
                    bytes[position..(position + count)]
                        .copy_from_slice(&offset.to_be_bytes()[(8 - count)..]);
                }
            }
        }
        bytes
    }

    // Forget the links of an object that nothing refers to anymore, and of those it was the last
    // one to refer to, recursively, as they are no longer reachable.
    fn release(&self, referrers: &mut [HashMap<usize, usize>], index: usize) {
        let mut queue = vec![index];
        while let Some(index) = queue.pop() {
            if index == self.root.0 || !referrers[index].is_empty() {
                continue;
            }
            for link in self.objects[index].links.iter() {
                if referrers[link.target.0].remove(&index).is_some() {
                    queue.push(link.target.0);
                }
            }
        }
    }

    // Return the objects referring to each object with their numbers of links, considering
    // only the objects reachable from the root.
    fn referrers(&self) -> Vec<HashMap<usize, usize>> {
        let mut referrers = vec![HashMap::new(); self.objects.len()];
        let mut reachable = vec![false; self.objects.len()];
        reachable[self.root.0] = true;
        let mut queue = vec![self.root.0];
        while let Some(index) = queue.pop() {
            for link in self.objects[index].links.iter() {
                *referrers[link.target.0].entry(index).or_default() += 1;
                if !reachable[link.target.0] {
                    reachable[link.target.0] = true;
                    queue.push(link.target.0);
                }
            }
        }
        referrers
    }
}

// Return the offset of a link if the target is placed after the object holding the link and
// within reach.
fn offset(positions: &[Option<usize>], object: usize, link: &Link) -> Option<u64> {
    let offset = positions[link.target.0]?.checked_sub(positions[object]?)? as u64;
    if offset >> (8 * link.size.count()) > 0 {
        return None;
    }
    Some(offset)
}
