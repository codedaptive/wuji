//! identical_untracked_candidates: the untracked files a folder move would write as they are, for
//! folder_move_past_identical_untracked. It asks ccvcslib's question 2 (`changed_between`, through Git::changed_files)
//! and 46 (`tree_entry`, through Git::tree_entry_kind and same_tree_entry), reading objects only. All of it asks git,
//! so it has no unit tests; the ZIT tests/typed/folder_move_identical_untracked.rs covers it.

use crate::same_tree_entry::same_tree_entry;
use crate::Git;
use std::path::PathBuf;
use wuji_types::{GitError, Oid};

/// The paths of `files` (the working copy's files as a tree) that differ from `old`, are absent from `old` and from
/// `index` (the index as a tree), and whose entry in `files` equals `new`'s: the same kind (a file, an executable file
/// or a link) and the same blob id. In git's order; empty when there is none.
pub(crate) fn identical_untracked_candidates(
    git: &Git,
    old: &Oid,
    index: &Oid,
    files: &Oid,
    new: &Oid,
) -> Result<Vec<PathBuf>, GitError> {
    let mut candidates = Vec::new();
    for path in git.changed_files(old, files)? {
        if git.tree_entry_kind(old, &path)?.is_none()
            && git.tree_entry_kind(index, &path)?.is_none()
            && same_tree_entry(git, files, new, &path)?
        {
            candidates.push(path);
        }
    }
    Ok(candidates)
}
