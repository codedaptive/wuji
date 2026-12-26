use crate::{state::State, Node};
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn move_tree(state: &mut State, from: &Path, to: &Path) -> io::Result<()> {
    let from = state.resolve(from, false)?;
    if let Some(parent) = from.parent() {
        state.refuse_marked(parent)?;
    }
    let folder = matches!(state.tree.get(&from).ok_or(ErrorKind::NotFound)?, Node::Folder(_));
    let to = state.resolve(to, false)?;
    if from == to {
        return Ok(());
    }
    if to.starts_with(&from) {
        return Err(ErrorKind::InvalidInput.into());
    }
    if folder && state.listing_refused.contains(&from) && from.parent() != to.parent() {
        return Err(ErrorKind::PermissionDenied.into());
    }
    refuse_destination(state, folder, &to)?;
    let moved = |path: &Path| {
        let mut dest = to.clone();
        dest.extend(path.iter().skip(from.iter().count()));
        dest
    };
    let marks: Vec<_> = state.listing_refused.iter().filter(|p| p.starts_with(&from)).map(|p| moved(p)).collect();
    state.listing_refused.retain(|p| !p.starts_with(&from) && !p.starts_with(&to));
    state.listing_refused.extend(marks);
    let paths: Vec<_> = state.tree.keys().filter(|p| p.starts_with(&from)).cloned().collect();
    for path in paths {
        if let Some(node) = state.tree.remove(&path) {
            state.tree.insert(moved(&path), node);
        }
    }
    Ok(())
}

fn refuse_destination(state: &State, folder: bool, to: &Path) -> io::Result<()> {
    if let Some(parent) = to.parent() {
        state.refuse_marked(parent)?;
    }
    state.refuse_marked(to)?;
    match state.tree.get(to) {
        Some(Node::Folder(_)) if !folder => Err(ErrorKind::IsADirectory.into()),
        Some(Node::Folder(_)) if state.tree.keys().any(|p| p.parent() == Some(to)) => {
            Err(ErrorKind::DirectoryNotEmpty.into())
        }
        Some(Node::File(_, _, _) | Node::Link(_, _)) if folder => Err(ErrorKind::NotADirectory.into()),
        None if to.parent().is_some_and(|p| !p.as_os_str().is_empty() && !state.tree.contains_key(p)) => {
            Err(ErrorKind::NotFound.into())
        }
        _ => Ok(()),
    }
}
