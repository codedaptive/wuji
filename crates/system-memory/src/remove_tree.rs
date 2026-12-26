use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn remove_tree(memory: &Memory, path: &Path) -> io::Result<bool> {
    let mut state = memory.lock();
    state.check(Method::RemoveTree)?;
    let path = state.resolve(path, false)?;
    if let Some(parent) = path.parent() {
        state.refuse_marked(parent)?;
    }
    if state.listing_refused.iter()
        .any(|key| key.starts_with(&path) && matches!(state.tree.get(key), Some(Node::Folder(_))))
    {
        return Err(ErrorKind::PermissionDenied.into());
    }
    let before = state.tree.len();
    state.tree.retain(|key, _| !key.starts_with(&path));
    state.listing_refused.retain(|key| !key.starts_with(&path));
    Ok(before != state.tree.len())
}
