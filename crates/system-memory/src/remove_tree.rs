use crate::{Memory, Method};
use std::io;
use std::path::Path;

pub(crate) fn remove_tree(memory: &Memory, path: &Path) -> io::Result<bool> {
    let mut state = memory.lock();
    state.check(Method::RemoveTree)?;
    let path = state.resolve(path, false)?;
    let before = state.tree.len();
    state.tree.retain(|key, _| !key.starts_with(&path));
    Ok(before != state.tree.len())
}
