use crate::{held_oplog::held_oplog, LogMemory};
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{IntentClose, MarkedRecord, OplogError};

pub(crate) fn close_intent<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, op_id: &str, close: IntentClose,
) -> Result<MarkedRecord, OplogError> {
    log.check_failure("close_intent")?;
    held_oplog(log, op_id, || {
        let mut state = log.lock();
        let closing = wuji_types::close_intent_record(&state.records, op_id, close, state.seconds)?;
        state.records.push(closing.clone());
        Ok(closing)
    })
}
