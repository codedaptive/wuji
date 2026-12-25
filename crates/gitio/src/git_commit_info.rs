use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::commit_info_from_details::commit_info_from_details;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{CommitInfo, GitError, Oid};

pub(crate) fn git_commit_info(git: &Git, commit: &Oid) -> Result<CommitInfo, GitError> {
    commit_info_from_details(
        GitVcs::default()
            .commit_details(&git.repo, &Revision(commit.as_str().to_string()))
            .map_err(git_error_from_vcs_error)?,
    )
}
