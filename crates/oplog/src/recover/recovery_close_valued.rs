use crate::store::{close_record, OplogError};
use wuji_types::{recovery_outcome, RecoveryDecision, ValuedRecord};

pub fn recovery_close_valued(
    intent: &ValuedRecord,
    decision: RecoveryDecision,
    at: u64,
) -> Result<ValuedRecord, OplogError> {
    let (phase, result) = recovery_outcome(decision, &intent.record.op_id, &intent.record.key)?;
    Ok(ValuedRecord {
        record: close_record(&intent.record, phase, result, at),
        values: intent.values.clone(),
    })
}
