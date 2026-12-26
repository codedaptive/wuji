use crate::{Memory, Method, Node};
use std::ffi::OsString;
use std::io::{self, ErrorKind};
use std::path::Path;

pub(crate) fn list(memory: &Memory, dir: &Path) -> io::Result<Option<Vec<OsString>>> {
    let mut state = memory.lock();
    state.check(Method::List)?;
    let dir = state.resolve(dir, true)?;
    match state.tree.get(&dir) {
        None => Ok(None),
        Some(Node::Folder(_)) if state.listing_refused.contains(&dir) => {
            Err(ErrorKind::PermissionDenied.into())
        }
        Some(Node::Folder(_)) => Ok(Some(state.tree.keys()
            .filter(|path| path.parent() == Some(&dir))
            .filter_map(|path| path.file_name().map(OsString::from)).collect())),
        Some(_) => Err(ErrorKind::NotADirectory.into()),
    }
}
