use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid, PatchId};

pub(crate) fn git_patch_id(git: &Git, commit: &Oid) -> Result<Option<PatchId>, GitError> {
    GitVcs::default()
        .change_identity(&git.repo, &Revision(commit.as_str().to_string())).map_err(git_error_from_vcs_error)?
        .as_deref()
        .map(PatchId::parse)
        .transpose()
}
