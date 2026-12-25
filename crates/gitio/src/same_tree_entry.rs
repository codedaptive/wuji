//! same_tree_entry: whether two trees hold the same file, executable file or link at a path, for
//! identical_untracked_candidates, receipt_candidates and folder_move_past_identical_untracked. It asks ccvcslib's
//! question 46 (`tree_entry`, through Git::tree_entry_kind and Git::tree_entry), reading objects only. All of it asks
//! git, so it has no unit tests; the ZITs tests/typed/folder_move_identical_untracked.rs and
//! tests/typed/folder_move_receipts.rs cover it.

use crate::Git;
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

/// Whether `path` is the same file, executable file or link in both trees: the same kind and the same blob id. A
/// folder, a nested repository or a path either tree lacks is not; tree_entry is asked only of blob kinds.
pub(crate) fn same_tree_entry(git: &Git, a: &Oid, b: &Oid, path: &Path) -> Result<bool, GitError> {
    match git.tree_entry_kind(a, path)? {
        Some(kind @ (TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link))
            if git.tree_entry_kind(b, path)? == Some(kind) =>
        {
            Ok(git.tree_entry(a, path)? == git.tree_entry(b, path)?)
        }
        _ => Ok(false),
    }
}
