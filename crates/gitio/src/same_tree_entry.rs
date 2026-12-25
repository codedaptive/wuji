use crate::git_tree_entry::git_tree_entry;
use crate::git_tree_entry_kind::git_tree_entry_kind;
use crate::Git;
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

pub(crate) fn same_tree_entry(git: &Git, a: &Oid, b: &Oid, path: &Path) -> Result<bool, GitError> {
    match git_tree_entry_kind(git, a, path)? {
        Some(kind @ (TreeEntryKind::File | TreeEntryKind::ExecutableFile | TreeEntryKind::Link))
            if git_tree_entry_kind(git, b, path)? == Some(kind) =>
        {
            Ok(git_tree_entry(git, a, path)? == git_tree_entry(git, b, path)?)
        }
        _ => Ok(false),
    }
}
