//! hooked_commit_outcome_from_vcs: ccvcslib's answer to question 91 (`commit_with_hooks_signed_if_configured`) as
//! gitio's HookedCommitOutcome.

use crate::oid_from_revision::oid_from_revision;
use crate::signing_failure_error::signing_failure_error;
use ccvcslib::{CommitHook, SignedHookedCommit};
use wuji_types::{GitError, HookedCommitOutcome, HookedCommitRefusal};

/// Committed keeps its message and reads its commit as an Oid, signed or not (a text that is not an id is
/// `Oid::parse`'s refusal); Refused names its hook "pre-commit" or "commit-msg" and keeps the exit code and output;
/// SigningFailed is signing_failure_error's GitError holding the signer's output.
pub(crate) fn hooked_commit_outcome_from_vcs(hooked: SignedHookedCommit) -> Result<HookedCommitOutcome, GitError> {
    Ok(match hooked {
        SignedHookedCommit::Committed { commit, message, signed: _ } => {
            HookedCommitOutcome::Committed { commit: oid_from_revision(commit)?, message }
        }
        SignedHookedCommit::Refused { hook, exit, output } => HookedCommitOutcome::Refused(HookedCommitRefusal {
            hook: match hook {
                CommitHook::PreCommit => "pre-commit",
                CommitHook::CommitMsg => "commit-msg",
            },
            code: exit,
            output,
        }),
        SignedHookedCommit::SigningFailed { output } => return Err(signing_failure_error(&output)),
    })
}
