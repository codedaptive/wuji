//! signed_commit_from_vcs: ccvcslib's answer to question 90 (`commit_tree_signed_if_configured`) as gitio's commit id.

use crate::oid_from_revision::oid_from_revision;
use crate::signing_failure_error::signing_failure_error;
use ccvcslib::SignedCommitOutcome;
use wuji_types::{GitError, Oid};

/// Committed reads its commit as an Oid, signed or not (a text that is not an id is `Oid::parse`'s refusal);
/// SigningFailed is signing_failure_error's GitError holding the signer's output.
pub(crate) fn signed_commit_from_vcs(outcome: SignedCommitOutcome) -> Result<Oid, GitError> {
    match outcome {
        SignedCommitOutcome::Committed { commit, .. } => oid_from_revision(commit),
        SignedCommitOutcome::SigningFailed { output } => Err(signing_failure_error(&output)),
    }
}
