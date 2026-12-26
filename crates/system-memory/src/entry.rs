use crate::{Memory, Method, Node};
use std::io;
use std::path::Path;
use wuji_types::{EntryFacts, FsEntryKind};

pub(crate) fn entry(memory: &Memory, path: &Path) -> io::Result<Option<EntryFacts>> {
    let mut state = memory.lock();
    state.check(Method::Entry)?;
    if let Some(kind) = state.entry_failures.get(path) {
        return Err((*kind).into());
    }
    let resolved = state.resolve(path, false)?;
    if let Some(parent) = resolved.parent() {
        state.refuse_marked(parent)?;
    }
    let (kind, size, target) = match state.tree.get(&resolved) {
        None => return Ok(None),
        Some(Node::File(data, _, _)) => (FsEntryKind::File, data.len(), None),
        Some(Node::Folder(_)) => (FsEntryKind::Folder, 0, None),
        Some(Node::Link(dest, _)) => (FsEntryKind::Link, dest.as_os_str().len(), Some(dest.clone())),
    };
    let len = u64::try_from(size).map_err(io::Error::other)?;
    Ok(Some(EntryFacts { kind, len, target }))
}
