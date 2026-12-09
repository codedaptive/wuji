//! The report of an op log lock refusal met by a verb that pushes under a push intent.
//! Shell API: publish_error_report and backup_error_report (on backup) call it.

use oplog::LockError;

use super::{lock_report, scoped_lock_report};
use crate::report::Report;

const MAY_HAVE_RUN: &str = "the push may have run; a repeat settles its intent";

/// Held, TakeoverInProgress and Contended: scoped_lock_report(verb, error, "the push may have run; a repeat settles
/// its intent"). The verb takes the op log lock for each op-log write: a leftover intent's close before the push, the
/// open of its own intent, and its close after the push; the error does not say which write met the lock, so the
/// push may already have run. Every other variant is lock_report(verb, error): BadName is refused before any lock is
/// taken, so its "nothing ran" stands.
pub(crate) fn push_lock_report(verb: &str, error: &LockError) -> Report {
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. } => {
            scoped_lock_report(verb, error, MAY_HAVE_RUN)
        }
        other => lock_report(verb, other),
    }
}
