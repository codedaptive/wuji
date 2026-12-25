use crate::{Memory, Method, Node};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

pub(crate) fn write_link(memory: &Memory, path: &Path, target: &[u8]) -> io::Result<()> {
    let mut state = memory.lock();
    state.check(Method::WriteLink)?;
    #[cfg(unix)]
    let target = PathBuf::from(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(target));
    #[cfg(not(unix))]
    let target = PathBuf::from(std::str::from_utf8(target).map_err(|_| ErrorKind::InvalidData)?.replace('/', "\\"));
    let path = state.resolve(path, false)?;
    state.parents(&path)?;
    let mtime = match state.tree.get(&path) {
        Some(Node::Folder(_)) => return Err(ErrorKind::IsADirectory.into()),
        Some(Node::File(_, secs, _) | Node::Link(_, secs)) => *secs,
        None => 0,
    };
    state.tree.insert(path, Node::Link(target, mtime));
    Ok(())
}
