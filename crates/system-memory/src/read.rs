use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn read(memory: &Memory, path: &Path) -> io::Result<Option<Vec<u8>>> {
    let mut state = memory.lock();
    state.check(Method::Read)?;
    if state.vanish_before_read(path) {
        let resolved = state.resolve(path, false)?;
        state.tree.remove(&resolved);
        state.listing_refused.remove(&resolved);
    }
    let resolved = state.resolve(path, true)?;
    if let Some(parent) = resolved.parent() {
        state.refuse_marked(parent)?;
    }
    match state.tree.get(&resolved) {
        Some(Node::File(data, _, _)) => Ok(Some(data.clone())),
        Some(_) => Err(ErrorKind::IsADirectory.into()),
        None => Ok(None),
    }
}
