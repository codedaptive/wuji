use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{OpPhase, OplogError, RefMove};

pub(crate) fn open_intent<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>, op_id: &str,
) -> Result<Option<Vec<RefMove>>, OplogError> {
    log.check_failure("open_intent")?;
    Ok(log.lock().records.iter().rev().find(|entry| entry.record.op_id == op_id)
        .filter(|entry| entry.record.phase == OpPhase::Intent)
        .map(|entry| entry.record.moves.clone()))
}
