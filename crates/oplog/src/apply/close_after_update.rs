use wuji_types::{Oid, UpdateRefsOutcome};

use wuji_types::{OpPhase, OpRecord, OpResult};
use crate::store::close_record;

pub(crate) fn close_after_update(
    intent: &OpRecord,
    outcome: &UpdateRefsOutcome,
    actual: Option<Oid>,
    at: u64,
) -> OpRecord {
    match outcome {
        UpdateRefsOutcome::Updated => close_record(intent, OpPhase::Done, OpResult::Moved, at),
        UpdateRefsOutcome::Stale { refname } => close_record(
            intent,
            OpPhase::Failed,
            OpResult::Stale {
                refname: refname.clone(),
                actual,
            },
            at,
        ),
    }
}
