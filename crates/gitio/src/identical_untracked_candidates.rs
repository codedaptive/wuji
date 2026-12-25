use crate::git_changed_files::git_changed_files;
use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::same_tree_entry::same_tree_entry;
use crate::Git;
use std::path::PathBuf;
use wuji_types::{GitError, Oid};

pub(crate) fn identical_untracked_candidates(
    git: &Git,
    old: &Oid,
    index: &Oid,
    files: &Oid,
    new: &Oid,
) -> Result<Vec<PathBuf>, GitError> {
    let mut candidates = Vec::new();
    for path in git_changed_files(git, old, files)? {
        if git_tree_entry_kind(git, old, &path)?.is_none()
            && git_tree_entry_kind(git, index, &path)?.is_none()
            && same_tree_entry(git, files, new, &path)?
        {
            candidates.push(path);
        }
    }
    Ok(candidates)
}
