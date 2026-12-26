use crate::state::State;
use crate::Node;
use std::io::{self, ErrorKind};
use std::path::Path;

impl State {
    pub fn refuse_marked(&self, dir: &Path) -> io::Result<()> {
        let nearest = dir.ancestors()
            .filter(|path| !path.as_os_str().is_empty())
            .find_map(|path| self.tree.get(path).map(|node| (path, node)));
        match nearest {
            Some((path, Node::Folder(_))) if self.listing_refused.contains(path) => {
                Err(ErrorKind::PermissionDenied.into())
            }
            _ => Ok(()),
        }
    }
}
