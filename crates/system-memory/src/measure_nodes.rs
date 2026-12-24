use crate::{state::State, Node};
use std::io;
use std::path::Path;
use wuji_types::{measure_entry, FsEntryKind, TreeSize};

pub(crate) fn measure_nodes(state: &mut State, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
    let path = state.resolve(path, false)?;
    let mut size = TreeSize { bytes: 0, newest: None };
    match state.tree.get(&path) {
        None => return Ok(size),
        Some(Node::Folder(_)) => {}
        Some(node) => return Ok(add(size, node)),
    }
    let mut vanished = None;
    state.tree.retain(|key, node| {
        let Ok(rest) = key.strip_prefix(&path) else { return true };
        if vanished.as_ref().is_some_and(|parent| key.starts_with(parent)) {
            return false;
        }
        let top = rest.iter().next();
        if top.is_some_and(|name| skip.iter().any(|s| name == *s)) {
            return true;
        }
        if state.vanish_after_list.remove(key) {
            vanished = Some(key.clone());
            return false;
        }
        if top.is_some() {
            size = add(size, node);
        }
        true
    });
    Ok(size)
}

fn add(size: TreeSize, node: &Node) -> TreeSize {
    let (kind, len, secs) = match node {
        Node::File(data, secs, _) => (FsEntryKind::File, data.len(), *secs),
        Node::Folder(secs) => (FsEntryKind::Folder, 0, *secs),
        Node::Link(target, secs) => (FsEntryKind::Link, target.as_os_str().len(), *secs),
    };
    measure_entry(size, kind, u64::try_from(len).unwrap_or(u64::MAX), Some(secs))
}
