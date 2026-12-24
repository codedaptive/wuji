use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{MarkedRecord, OpPhase, OpRecord, OpResult};

impl<'a, G: ?Sized + GitRefs + GitHistory> LogMemory<'a, G> {
    pub(crate) fn close(&self, mut entry: MarkedRecord, result: OpResult) -> OpRecord {
        let mut state = self.lock();
        let phase = match result {
            OpResult::Moved => OpPhase::Done,
            _ => OpPhase::Failed,
        };
        entry.record = wuji_types::close_record(&entry.record, phase, result, state.seconds);
        let record = entry.record.clone();
        state.records.push(entry);
        record
    }
}
