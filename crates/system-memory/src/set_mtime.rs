use crate::{Memory, Node};
use std::path::Path;
use wuji_types::DENIED;

impl Memory {
    pub fn set_mtime(&self, path: &Path, secs: u64) {
        let mut state = self.lock();
        let Ok(target) = state.resolve(path, true) else { return };
        if target.parent().and_then(|parent| state.first_marked(parent)).is_some() {
            panic!("set_mtime {}: {}", path.display(), DENIED);
        }
        if let Some(Node::File(_, time, _) | Node::Folder(time)) = state.tree.get_mut(&target) {
            *time = secs;
        }
    }
}
