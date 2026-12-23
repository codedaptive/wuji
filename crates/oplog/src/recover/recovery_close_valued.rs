use super::recovery_close;
use wuji_types::{RecoveryDecision, ValuedRecord};
use crate::store::OplogError;

/// recovery_close on the intent's record, carrying the intent's values into the closing record in their
/// order; Mixed is recovery_close's OplogError::Mixed.
pub fn recovery_close_valued(
    intent: &ValuedRecord,
    decision: RecoveryDecision,
    at: u64,
) -> Result<ValuedRecord, OplogError> {
    Ok(ValuedRecord {
        record: recovery_close(&intent.record, decision, at)?,
        values: intent.values.clone(),
    })
}
