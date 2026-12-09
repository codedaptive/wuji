//! The report of the op log refusing or failing the op that moves zone/<zone> to a zone folder's new commit, in the
//! cli's own words. run_commit_files_zone calls it for apply_protected's error.

use gitio::Oid;
use oplog::{LockError, OplogError};

use crate::landing::protected_refusal;
use crate::lock::scoped_lock_report;
use crate::report::{failure_report, Report};

/// `zone_ref` is refs/heads/zone/<zone>; `commit` the commit already written, with the folder's index already set for
/// the named paths.
/// - Protected: protected_refusal (exit 3) naming the ref, its protector and the move.
/// - Lock, when the op log lock is busy (Held, TakeoverInProgress or Contended): scoped_lock_report (exit 4), a held
///   one naming its holder, its line ending that the commit was written and the index set, and that `zone_ref` did
///   not move: apply_protected takes the op log lock before it writes the op, so a busy lock means the op did not run.
/// - Any other lock error (a lock file error, or one met releasing the lock after the op ran): failure_report (exit
///   5) that the op log's lock could not be taken or released, so `zone_ref` may or may not have moved, the commit
///   written and the index set. If the op ran, its closing record was written before the lock was released.
/// - Any other: failure_report (exit 5) that the op log could not move `zone_ref` to `commit`, the commit written and
///   the index set.
pub(crate) fn zone_commit_apply_report(verb: &str, zone_ref: &str, commit: &Oid, error: &OplogError) -> Report {
    match error {
        OplogError::Protected { refname, current, new, by } => {
            protected_refusal(verb, refname, current.as_ref(), new, by)
        }
        OplogError::Lock(
            lock @ (LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. }),
        ) => scoped_lock_report(
            verb,
            lock,
            &format!(
                "the commit {commit} was written and the folder's index set for the named paths; {zone_ref} did not \
                 move"
            ),
        ),
        OplogError::Lock(_) => failure_report(
            verb,
            &format!(
                "the op log's lock could not be taken or released, so {zone_ref} may or may not have moved; the \
                 commit was written and the folder's index set for the named paths"
            ),
        ),
        _ => failure_report(
            verb,
            &format!(
                "the op log could not move {zone_ref} to {commit}; the commit was written and the folder's index set \
                 for the named paths"
            ),
        ),
    }
}
