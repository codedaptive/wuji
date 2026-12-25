use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::path_kind_from_entry_kind::path_kind_from_entry_kind;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::Path;
use wuji_types::{GitError, Oid, PathKind};

pub(crate) fn git_path_kind(git: &Git, tree: &Oid, path: &Path) -> Result<Option<PathKind>, GitError> {
    Ok(GitVcs::default()
        .tree_entry(&git.repo, &Revision(tree.as_str().to_string()), path).map_err(git_error_from_vcs_error)?
        .map(|entry| path_kind_from_entry_kind(entry.kind)))
}
