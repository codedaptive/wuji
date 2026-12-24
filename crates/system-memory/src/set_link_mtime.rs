use crate::{Memory, Node};
use std::path::Path;

impl Memory {
    pub fn set_link_mtime(&self, path: &Path, secs: u64) {
        let mut state = self.lock();
        let Ok(target) = state.resolve(path, false) else { return };
        if let Some(Node::File(_, time, _) | Node::Folder(time) | Node::Link(_, time)) = state.tree.get_mut(&target) {
            *time = secs;
        }
    }
}
