use crate::{Memory, Node};
use std::io;
use std::path::Path;

impl Memory {
    pub fn set_mtime(&self, path: &Path, secs: u64) {
        let mut state = self.lock();
        let Ok(target) = state.resolve(path, true) else { return };
        if target.parent().and_then(|parent| state.first_marked(parent)).is_some() {
            panic!("set_mtime {}: {}", path.display(), io::Error::from_raw_os_error(13));
        }
        if let Some(Node::File(_, time, _) | Node::Folder(time)) = state.tree.get_mut(&target) {
            *time = secs;
        }
    }
}
