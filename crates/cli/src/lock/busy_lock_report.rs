//! The report of an op log lock refusal met part way through a verb, when the lock being busy does not mean nothing
//! ran. Shell API: publish_error_report, backup_error_report, land_error_report (on land), squash_error_report,
//! commit_files_error_report and after_publish_error_report call it.

use oplog::LockError;

use super::{lock_report, scoped_lock_report};
use crate::report::Report;

/// Held, TakeoverInProgress and Contended (the lock busy): scoped_lock_report(verb, error, scope), so the line ends
/// "; {scope}" in place of "; nothing ran". Every other lock error is lock_report(verb, error) unchanged: BadName is
/// refused before any lock is taken, so its line keeps "; nothing ran", and a file error is a failure.
pub(crate) fn busy_lock_report(verb: &str, error: &LockError, scope: &str) -> Report {
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. } => {
            scoped_lock_report(verb, error, scope)
        }
        other => lock_report(verb, other),
    }
}
