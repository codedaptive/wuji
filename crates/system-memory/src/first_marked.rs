use crate::state::State;
use crate::Node;
use std::path::{Path, PathBuf};

impl State {
    pub fn first_marked(&self, path: &Path) -> Option<PathBuf> {
        path.ancestors()
            .filter(|path| !path.as_os_str().is_empty())
            .filter(|path| matches!(self.tree.get(*path), Some(Node::Folder(_))) && self.listing_refused.contains(*path))
            .last()
            .map(Path::to_path_buf)
    }
}
