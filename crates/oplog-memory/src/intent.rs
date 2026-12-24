use wuji_types::{MarkedRecord, Op, OpPhase, OpRecord};

pub(crate) fn intent(op: &Op, values: &[(String, String)]) -> MarkedRecord {
    MarkedRecord {
        record: OpRecord {
            op_id: op.op_id.clone(), key: op.key.clone(), kind: op.kind.clone(),
            actor: op.actor.clone(), reason: op.reason.clone(), at: op.at,
            phase: OpPhase::Intent, moves: op.moves.clone(), result: None,
        },
        values: values.to_vec(),
        remote: None,
    }
}
