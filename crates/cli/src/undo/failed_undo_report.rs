//! failed_undo_report: the report of an undo op oplog answered Failed: a ref was not where the plan read it, or the
//! op's step refused it, so nothing moved. run_undo holds join-<zone>, so a stale ref moved outside Wuji.

use wuji_types::{OpRecord, OpResult, OplogError};

use super::undo_error_report;
use verbs::report::{failure_report, Report};

/// For a Stale result, undo_error_report's MovedSince refusal (exit 3) naming `target_op`, the stale ref and that it
/// moved outside Wuji. A Failed record whose step refused it is failure_report naming the undo op and why; any other
/// result (moved, not moved, or none) is failure_report naming the undo op.
pub fn failed_undo_report(target_op: &str, failed: &OpRecord) -> Report {
    match &failed.result {
        Some(OpResult::Stale { refname, actual }) => undo_error_report(&OplogError::MovedSince {
            op_id: target_op.to_string(),
            refname: refname.clone(),
            left: failed.moves.iter().find(|one| one.refname == *refname).and_then(|one| one.old.clone()),
            actual: actual.clone(),
            moved_by: None,
        }),
        Some(OpResult::StepRefused { why }) => failure_report(
            "undo",
            &format!("the undo op {} moved nothing, refused by its step: {why}", failed.op_id),
        ),
        Some(OpResult::Moved) | Some(OpResult::NotMoved { .. }) | None => {
            failure_report("undo", &format!("the undo op {} failed and moved nothing", failed.op_id))
        }
    }
}
