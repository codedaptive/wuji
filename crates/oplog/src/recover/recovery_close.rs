use wuji_types::Oid;

use super::RecoveryDecision;
use wuji_types::{OpPhase, OpRecord, OpResult};
use crate::store::{close_record, OplogError, RefMove};

pub(crate) fn recovery_close(
    intent: &OpRecord,
    decision: RecoveryDecision,
    at: u64,
) -> Result<OpRecord, OplogError> {
    match decision {
        RecoveryDecision::Done => Ok(close_record(intent, OpPhase::Done, OpResult::Moved, at)),
        RecoveryDecision::Failed(refs) => Ok(close_record(intent, OpPhase::Failed, not_moved(refs), at)),
        RecoveryDecision::Mixed(refs) => Err(OplogError::Mixed {
            op_id: intent.op_id.clone(),
            key: intent.key.clone(),
            refs,
        }),
    }
}

fn not_moved(refs: Vec<(RefMove, Option<Oid>)>) -> OpResult {
    OpResult::NotMoved {
        refs: refs.into_iter().map(|(m, actual)| (m.refname, actual)).collect(),
    }
}
