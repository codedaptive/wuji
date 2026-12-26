use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn remove_dir(memory: &Memory, path: &Path) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::RemoveDir)?;
    let path = state.resolve(path, false)?;
    if let Some(parent) = path.parent() {
        state.refuse_marked(parent)?;
    }
    if !matches!(state.tree.get(&path).ok_or(ErrorKind::NotFound)?, Node::Folder(_)) {
        return Err(ErrorKind::NotADirectory.into());
    }
    if state.tree.keys().any(|key| key.parent() == Some(&path)) {
        return Err(ErrorKind::DirectoryNotEmpty.into());
    }
    state.tree.remove(&path);
    state.listing_refused.retain(|key| !key.starts_with(&path));
    Ok(())
}
