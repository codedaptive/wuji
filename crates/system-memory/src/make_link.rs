use crate::Memory;
use crate::Node;
use std::path::Path;

impl Memory {
    pub fn make_link(&self, target: &Path, link: &Path) {
        let mut state = self.lock();
        if state.parents(link).is_ok() && !matches!(state.tree.get(link), Some(Node::Folder(_))) {
            state.tree.insert(link.to_owned(), Node::Link(target.to_owned(), 0));
        }
    }
}
