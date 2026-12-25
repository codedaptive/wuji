use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::replay_outcome_from_vcs::replay_outcome_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use wuji_types::{GitError, Oid, ReplayOutcome};

pub(crate) fn git_replay(git: &Git, attr_source: &Oid, onto: &Oid, base: &Oid, tip_ref: &str) -> Result<ReplayOutcome, GitError> {
    replay_outcome_from_vcs(GitVcs::default().replay_onto(
        &git.repo,
        &Revision(base.as_str().to_string()),
        tip_ref,
        &Revision(onto.as_str().to_string()),
        &Revision(attr_source.as_str().to_string()),
    ).map_err(git_error_from_vcs_error)?)
}
