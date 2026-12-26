use crate::{state::State, Node};
use std::io::{self, ErrorKind};
use std::path::{Component, Path, PathBuf};

pub(crate) fn canonical(state: &State, path: &Path) -> io::Result<PathBuf> {
    let mut pending = path.to_owned();
    'walk: for _ in 0..=40 {
        let mut resolved = PathBuf::new();
        let mut parts = pending.components();
        while let Some(part) = parts.next() {
            match part {
                Component::CurDir => continue,
                Component::ParentDir => {
                    resolved.pop();
                    continue;
                }
                Component::Prefix(_) | Component::RootDir => {
                    resolved.push(part);
                    continue;
                }
                Component::Normal(name) => resolved.push(name),
            }
            if let Some(parent) = resolved.parent() {
                state.refuse_marked(parent)?;
            }
            match state.tree.get(&resolved).ok_or(ErrorKind::NotFound)? {
                Node::Link(target, _) => {
                    resolved.pop();
                    resolved.push(target);
                    resolved.extend(parts);
                    pending = resolved;
                    continue 'walk;
                }
                Node::File(_, _, _) if parts.next().is_some() => {
                    return Err(ErrorKind::NotADirectory.into());
                }
                Node::File(_, _, _) | Node::Folder(_) => {}
            }
        }
        return Ok(resolved);
    }
    Err(io::Error::other("too many symbolic links"))
}
