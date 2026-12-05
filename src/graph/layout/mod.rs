use super::{Index, Link, Object};
use crate::Result;

#[cfg(test)]
mod tests;

// Objects to be placed, where an object attached to another is placed right after it, together
// with the other objects attached to the latter, in the order of attachment.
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

    // Return the first link in the order of placement whose offset does not fit.
    pub fn overflow(&self, order: &[usize], positions: &[Option<usize>]) -> Option<(usize, usize)> {
        order.iter().copied().find_map(|index| {
            self.objects[index]
                .links
                .iter()
                .position(|link| offset(positions, index, link).is_none())
                .map(|link| (index, link))
        })
    }

    // Attach the target of a link to the object holding the link. The target is copied first if
    // it is attached to another object or other objects refer to it, and the copy takes its place
    // in all the links of the object.
    pub fn attach(&mut self, object: usize, link: usize) -> Result<()> {
        let Link { size, target, .. } = self.objects[object].links[link];
        let mut target = target.0;
        if self.attached[target] == Some(object) {
            raise!(
                "found an offset that does not fit into {} bytes",
                size.count(),
            );
        }
        let reachable = self.reachable();
        let shared = self.attached[target].is_some()
            || self.objects.iter().enumerate().any(|(index, other)| {
                index != object
                    && reachable[index]
                    && other.links.iter().any(|link| link.target.0 == target)
            });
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
            target = copy;
        }
        self.attachments[object].push(target);
        self.attached[target] = Some(object);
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

    fn reachable(&self) -> Vec<bool> {
        let mut reachable = vec![false; self.objects.len()];
        reachable[self.root.0] = true;
        let mut queue = vec![self.root.0];
        while let Some(index) = queue.pop() {
            for link in self.objects[index].links.iter() {
                if !reachable[link.target.0] {
                    reachable[link.target.0] = true;
                    queue.push(link.target.0);
                }
            }
        }
        reachable
    }
}

// Return the offset of a link if it fits, which requires the target to be placed after the
// object holding the link and within the reach of the offset.
fn offset(positions: &[Option<usize>], object: usize, link: &Link) -> Option<u64> {
    let offset = positions[link.target.0]?.checked_sub(positions[object]?)? as u64;
    if offset >> (8 * link.size.count()) > 0 {
        return None;
    }
    Some(offset)
}
