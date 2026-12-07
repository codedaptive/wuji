//! read_root_answer: lstat a folder's root, walking up from it when it is not found.
//! No unit test: it asks the filesystem. Covered by the ZITs in tests/folders/presence.rs.

use std::io::ErrorKind;
use std::path::Path;

use super::{walk_up, RootAnswer};

/// lstat, so a symlink at the root answers as not a folder rather than as what it points to.
pub(crate) fn read_root_answer(root: &Path) -> RootAnswer {
    match std::fs::symlink_metadata(root) {
        Ok(meta) if meta.is_dir() => RootAnswer::Folder,
        Ok(_) => RootAnswer::NotFolder,
        Err(e) if e.kind() == ErrorKind::NotFound => RootAnswer::NotFound(walk_up(root)),
        Err(e) => RootAnswer::Failed(e.to_string()),
    }
}
