use crate::{denied::DENIED, state::State, Node};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use wuji_types::{measure_entry, measure_entry_error, FsEntryKind, TreeSize};

pub(crate) fn measure_nodes(state: &mut State, path: &Path, skip: &[&str]) -> io::Result<TreeSize> {
    let root = state.resolve(path, false)?;
    if root.parent().and_then(|parent| state.first_marked(parent)).is_some() {
        return Err(measure_entry_error(path, io::Error::new(ErrorKind::PermissionDenied, DENIED)));
    }
    let empty = TreeSize { bytes: 0, newest: None };
    match state.entry_failures.get(path).or_else(|| state.entry_failures.get(&root)) {
        Some(ErrorKind::NotFound) => return Ok(empty),
        Some(kind) => return Err(measure_entry_error(path, io::Error::from(*kind))),
        None => {}
    }
    match state.tree.get(&root) {
        None => return Ok(empty),
        Some(Node::Folder(_)) if state.listing_refused.contains(&root) => {
            return Err(measure_entry_error(path, io::Error::from(ErrorKind::PermissionDenied)));
        }
        Some(Node::Folder(_)) => {}
        Some(node) => return Ok(add(empty, node)),
    }
    let (size, vanished) = walk(state, path, &root, skip, empty)?;
    for gone in vanished {
        state.vanish_after_list.remove(&gone);
        state.tree.retain(|key, _| !key.starts_with(&gone));
        state.listing_refused.retain(|key| !key.starts_with(&gone));
    }
    Ok(size)
}

fn walk(
    state: &State,
    path: &Path,
    root: &Path,
    skip: &[&str],
    mut size: TreeSize,
) -> io::Result<(TreeSize, Vec<PathBuf>)> {
    let mut vanished: Vec<PathBuf> = Vec::new();
    let mut gone: Option<&Path> = None;
    let entries = state.tree.range(root.to_owned()..);
    for (key, rest, node) in entries.map_while(|(key, node)| Some((key, key.strip_prefix(root).ok()?, node))) {
        let top = rest.iter().next();
        if gone.is_some_and(|gone| key.starts_with(gone))
            || top.is_some_and(|name| skip.iter().any(|s| name == *s))
        {
            continue;
        }
        if state.vanish_after_list.contains(key) {
            vanished.push(key.clone());
            gone = Some(key);
            continue;
        }
        match state.entry_failures.get(key) {
            Some(ErrorKind::NotFound) => {
                gone = Some(key);
                continue;
            }
            Some(kind) => return Err(measure_entry_error(&path.join(rest), io::Error::from(*kind))),
            None => {}
        }
        if matches!(node, Node::Folder(_)) && state.listing_refused.contains(key) {
            return Err(measure_entry_error(&path.join(rest), io::Error::from(ErrorKind::PermissionDenied)));
        }
        if top.is_some() {
            size = add(size, node);
        }
    }
    Ok((size, vanished))
}

fn add(size: TreeSize, node: &Node) -> TreeSize {
    let (kind, len, secs) = match node {
        Node::File(data, secs, _) => (FsEntryKind::File, data.len(), *secs),
        Node::Folder(secs) => (FsEntryKind::Folder, 0, *secs),
        Node::Link(target, secs) => (FsEntryKind::Link, target.as_os_str().len(), *secs),
    };
    measure_entry(size, kind, u64::try_from(len).unwrap_or(u64::MAX), Some(secs))
}
