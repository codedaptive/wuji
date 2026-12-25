use crate::git_changed_files::git_changed_files;
use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::same_tree_entry::same_tree_entry;
use crate::Git;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, Oid, TreeEntryKind};

pub(crate) fn receipt_candidates(
    git: &Git,
    old: &Oid,
    index: &Oid,
    files: &Oid,
    new: &Oid,
    receipts: &dyn Fn(&Path) -> bool,
) -> Result<Vec<PathBuf>, GitError> {
    let mut candidates = Vec::new();
    for path in git_changed_files(git, old, files)?.into_iter().filter(|path| receipts(path)) {
        if git_tree_entry_kind(git, old, &path)?.is_none()
            && git_tree_entry_kind(git, index, &path)?.is_none()
            && is_blob(git_tree_entry_kind(git, new, &path)?)
            && is_blob(git_tree_entry_kind(git, files, &path)?)
            && !same_tree_entry(git, files, new, &path)?
        {
            candidates.push(path);
        }
    }
    for path in git_changed_files(git, old, new)?.into_iter().filter(|path| receipts(path)) {
        if removed_by_move(git, old, index, files, new, &path)? {
            candidates.push(path);
        }
    }
    Ok(candidates)
}

fn removed_by_move(
    git: &Git,
    old: &Oid,
    index: &Oid,
    files: &Oid,
    new: &Oid,
    path: &Path,
) -> Result<bool, GitError> {
    Ok(git_tree_entry_kind(git, new, path)?.is_none()
        && git_tree_entry_kind(git, old, path)?.is_some()
        && git_tree_entry_kind(git, index, path)?.is_none()
        && is_blob(git_tree_entry_kind(git, files, path)?))
}

fn is_blob(kind: Option<TreeEntryKind>) -> bool {
    matches!(kind, Some(TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link))
}
