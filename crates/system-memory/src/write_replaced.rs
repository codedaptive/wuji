use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn write_replaced(memory: &Memory, method: Method, path: &Path, bytes: &[u8], flags: i64) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(method)?;
    let path = state.resolve(path, false)?;
    state.parents(&path)?;
    let mtime = match state.tree.get(&path) {
        Some(Node::Folder(_)) => return Err(ErrorKind::IsADirectory.into()),
        Some(Node::File(_, secs, _)) => *secs,
        _ => 0,
    };
    state.tree.insert(path, Node::File(bytes.to_vec(), mtime, flags));
    Ok(())
}
