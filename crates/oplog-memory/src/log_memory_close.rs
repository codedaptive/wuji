use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{OpPhase, OpRecord, OpResult, ValuedRecord};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub(crate) fn close(&self, mut entry: ValuedRecord, result: OpResult) -> OpRecord {
        let mut state = self.lock();
        entry.record.at = state.seconds;
        entry.record.phase = match result {
            OpResult::Moved => OpPhase::Done,
            _ => OpPhase::Failed,
        };
        entry.record.result = Some(result);
        let record = entry.record.clone();
        state.records.push(entry);
        record
    }
}
