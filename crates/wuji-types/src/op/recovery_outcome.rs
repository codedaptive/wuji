use crate::{OpPhase, OpResult, OplogError, RecoveryDecision};

pub fn recovery_outcome(
    decision: RecoveryDecision,
    op_id: &str,
    key: &str,
) -> Result<(OpPhase, OpResult), OplogError> {
    match decision {
        RecoveryDecision::Done => Ok((OpPhase::Done, OpResult::Moved)),
        RecoveryDecision::Failed(refs) => Ok((
            OpPhase::Failed,
            OpResult::NotMoved {
                refs: refs.into_iter().map(|(m, actual)| (m.refname, actual)).collect(),
            },
        )),
        RecoveryDecision::Mixed(refs) => Err(OplogError::Mixed {
            op_id: op_id.into(),
            key: key.into(),
            refs,
        }),
    }
}
