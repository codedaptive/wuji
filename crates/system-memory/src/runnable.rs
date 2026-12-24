use crate::{executable::EXECUTABLE, Memory, Node};
use std::path::Path;

pub(crate) fn runnable(memory: &Memory, path: &Path) -> bool {
    let state = memory.lock();
    let Ok(path) = state.resolve(path, true) else { return false };
    match state.tree.get(&path) {
        Some(Node::File(_, _, flags)) => !cfg!(unix) || flags & EXECUTABLE != 0,
        _ => false,
    }
}
