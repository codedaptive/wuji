use crate::{Memory, Method, Node};
use std::io;
use std::path::Path;

#[cfg(target_os = "macos")]
const FOLDER_REFUSAL: i32 = 1;
#[cfg(target_os = "linux")]
const FOLDER_REFUSAL: i32 = 21;
#[cfg(windows)]
const FOLDER_REFUSAL: i32 = 5;

pub(crate) fn remove_file(memory: &Memory, path: &Path) -> io::Result<bool> {
    let mut state = memory.lock();
    state.check(Method::RemoveFile)?;
    let resolved = state.resolve(path, false)?;
    if let Some(parent) = resolved.parent() {
        state.refuse_marked(parent)?;
    }
    if matches!(state.tree.get(&resolved), Some(Node::Folder(_))) {
        return Err(io::Error::from_raw_os_error(FOLDER_REFUSAL));
    }
    let vanished = state.vanish.remove(path);
    Ok(state.tree.remove(&resolved).is_some() && !vanished)
}
