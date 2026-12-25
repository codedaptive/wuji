use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::tree_entry_kind_from_revision_entry_kind::tree_entry_kind_from_revision_entry_kind;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;
use wuji_types::{GitError, Oid, TreeEntryKind};

pub(crate) fn git_tree_entry_kind(git: &Git, tree: &Oid, path: &Path) -> Result<Option<TreeEntryKind>, GitError> {
    let entry = GitVcs::default().tree_entry(&git.repo, &Revision(tree.as_str().to_string()), path)
        .map_err(git_error_from_vcs_error)?;
    Ok(entry.map(|entry| tree_entry_kind_from_revision_entry_kind(entry.kind)))
}
