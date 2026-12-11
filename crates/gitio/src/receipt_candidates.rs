//! receipt_candidates: the untracked receipts in a folder move's way, which it deletes before moving, for
//! folder_move_past_identical_untracked. It asks ccvcslib's question 2 (`changed_between`, through
//! Git::changed_files), then the caller's receipts predicate, then question 46 (`tree_entry`, through
//! Git::tree_entry_kind and same_tree_entry), reading objects only. All of it asks git, so it has no unit tests; the ZIT
//! tests/typed/folder_move_receipts.rs covers it.

use crate::same_tree_entry::same_tree_entry;
use crate::{Git, GitError, Oid, TreeEntryKind};
use std::path::{Path, PathBuf};

/// The paths of `files` (the working copy's files as a tree) that differ from `old`, that `receipts` matches, that are
/// absent from `old` and from `index` (the index as a tree), where both `files` and `new` hold a file, an executable
/// file or a link, and whose entry in `files` differs from `new`'s. Paths are from the working copy's top, in git's
/// order; empty when there is none. A folder or nested repository in `files` is never a candidate.
pub(crate) fn receipt_candidates(
    git: &Git,
    old: &Oid,
    index: &Oid,
    files: &Oid,
    new: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, GitError> {
    let mut candidates = Vec::new();
    // The predicate is asked before the per-path tree reads (question 46): it reads nothing, and most changed paths
    // are not receipts.
    for path in git.changed_files(old, files)?.into_iter().filter(|path| receipts(path)) {
        if git.tree_entry_kind(old, &path)?.is_none()
            && git.tree_entry_kind(index, &path)?.is_none()
            && is_blob(git.tree_entry_kind(new, &path)?)
            && is_blob(git.tree_entry_kind(files, &path)?)
            && !same_tree_entry(git, files, new, &path)?
        {
            candidates.push(path);
        }
    }
    Ok(candidates)
}

/// Whether an entry is one of the kinds same_tree_entry compares: a file, an executable file or a link.
fn is_blob(kind: Option<TreeEntryKind>) -> bool {
    matches!(kind, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link))
}
