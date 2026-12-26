use wuji_types::{OpRecord, OpResult, OplogError};

use super::undo_error_report;
use verbs::report::{failure_report, Holder, Report};

pub fn failed_undo_report(target_op: &str, failed: &OpRecord, holder: Holder) -> Report {
    match &failed.result {
        Some(OpResult::Stale { refname, actual }) => {
            let moved = OplogError::MovedSince {
                op_id: target_op.to_string(),
                refname: refname.clone(),
                left: failed.moves.iter().find(|one| one.refname == *refname).and_then(|one| one.old.clone()),
                actual: actual.clone(),
                moved_by: None,
            };
            undo_error_report(&moved, holder)
        }
        Some(OpResult::Moved) | Some(OpResult::NotMoved { .. }) | Some(OpResult::StepRefused { .. }) | None => {
            failure_report("undo", &format!("the undo op {} failed and moved nothing", failed.op_id))
        }
    }
}
