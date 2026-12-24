use super::{close_record, open_intents_in, IntentClose, MarkedRecord, OpPhase, OpResult};
use crate::OplogError;

pub fn close_intent_record(
    records: &[MarkedRecord],
    op_id: &str,
    close: IntentClose,
    at: u64,
) -> Result<MarkedRecord, OplogError> {
    let intent = open_intents_in(records, |m| &m.record)
        .into_iter()
        .rev()
        .find(|m| m.record.op_id == op_id)
        .ok_or_else(|| OplogError::NotOpen { op_id: op_id.to_string() })?;
    let (phase, result) = match close {
        IntentClose::Done => (OpPhase::Done, OpResult::Moved),
        IntentClose::Failed { refs } => (OpPhase::Failed, OpResult::NotMoved { refs }),
    };
    Ok(MarkedRecord {
        record: close_record(&intent.record, phase, result, at),
        values: intent.values.clone(),
        remote: intent.remote.clone(),
    })
}
