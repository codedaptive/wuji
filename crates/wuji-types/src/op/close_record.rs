use super::{OpPhase, OpRecord, OpResult};

pub fn close_record(intent: &OpRecord, phase: OpPhase, result: OpResult, at: u64) -> OpRecord {
    OpRecord {
        at,
        phase,
        result: Some(result),
        ..intent.clone()
    }
}
