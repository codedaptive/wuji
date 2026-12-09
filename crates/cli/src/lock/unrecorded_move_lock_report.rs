//! The report of an op log lock refusal that folders::move_folder met at its branch move.
//! Shell API: integration_move_lock_report and move_refusal_report call it.

use oplog::LockError;

use super::{lock_report, scoped_lock_report};
use crate::report::Report;

const UNRECORDED: &str = "the folder's files and index moved to the new tip, but its branch did not move and the op \
                          log did not record the move";

/// Held, TakeoverInProgress and Contended: scoped_lock_report(verb, error, UNRECORDED), with next "repeat the same
/// command later: the repeat finds the files at the new tip and moves the branch". move_folder moves the folder's
/// files and index first; only with the branch at the old tip does it apply the folder-move op, the one step that
/// takes the op log's lock, and a lock refusal stops that apply before it writes. A repeat finds the branch still at
/// the old tip, moves files already at the new tip (a two-tree move that changes nothing), then applies the op.
/// Every other variant is lock_report(verb, error).
pub(crate) fn unrecorded_move_lock_report(verb: &str, error: &LockError) -> Report {
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. } => Report {
            next: "repeat the same command later: the repeat finds the files at the new tip and moves the branch"
                .to_string(),
            ..scoped_lock_report(verb, error, UNRECORDED)
        },
        other => lock_report(verb, other),
    }
}
