use crate::{Memory, Node};
use std::path::Path;

impl Memory {
    pub fn set_mtime(&self, path: &Path, secs: u64) {
        if let Some(node) = self.lock().tree.get_mut(path) {
            match node {
                Node::File(_, time) | Node::Folder(time) | Node::Link(_, time) => *time = secs,
            }
        }
    }
}
