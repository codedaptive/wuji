//! resolution_key_at: the remembered-resolutions store name for one conflicted path. resolution_key_at_tests covers
//! a full key, a side with no entry, a side holding a folder, and a git failure, with the calls each makes.

use crate::replay_git::ReplayGit;
use crate::resolution_name::resolution_name;
use gitio::{GitError, Oid, TreeEntryError};
use std::path::Path;

/// The store name for the blobs at `path` in `base`, `ours` and `theirs` (trees or commits), asked in that order and
/// stopping at the first side with no blob there: no entry, or a folder or submodule (NotABlob), is no key, Ok(None).
/// A git failure is returned.
pub(crate) fn resolution_key_at(
    git: &impl ReplayGit,
    base: &Oid,
    ours: &Oid,
    theirs: &Oid,
    path: &Path,
) -> Result<Option<String>, GitError> {
    let mut blobs = Vec::with_capacity(3);
    for tree in [base, ours, theirs] {
        match git.tree_entry_typed(tree, path) {
            Ok(Some(blob)) => blobs.push(blob),
            Ok(None) | Err(TreeEntryError::NotABlob { .. }) => return Ok(None),
            Err(TreeEntryError::Git(error)) => return Err(error),
        }
    }
    Ok(resolution_name(blobs.first(), blobs.get(1), blobs.get(2)))
}
