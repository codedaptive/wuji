use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::in_folder::in_folder;
use crate::listing_from_query::listing_from_query;
use crate::usable_worktree_path::usable_worktree_path;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::path::Path;
use wuji_types::{BaselineQuery, GitError};

pub(crate) fn git_output_chars(git: &Git, folder: &Path, query: &BaselineQuery) -> Result<u64, GitError> {
    usable_worktree_path(folder)?;
    in_folder(folder, || -> Result<u64, GitError> {
        let vcs = GitVcs::default();
        vcs.listing_size(
            folder,
            listing_from_query(query, |name| {
                vcs.resolve_revision(folder, name).map_err(git_error_from_vcs_error)?
                    .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a revision: {name:?}")))
            })?,
        ).map_err(git_error_from_vcs_error)
    })
}
