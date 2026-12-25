use crate::git_update_refs_labelled::git_update_refs_labelled;
use crate::Git;
use wuji_types::{GitError, RefUpdate, UpdateRefsOutcome};

pub(crate) fn git_update_refs(git: &Git, updates: &[RefUpdate]) -> Result<UpdateRefsOutcome, GitError> {
    git_update_refs_labelled(git, updates, None)
}
