use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::OpRecord;

pub(crate) fn local_records<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Vec<OpRecord> {
    log.lock().records.iter().filter(|entry| !entry.is_remote_marked())
        .map(|entry| entry.record.clone()).collect()
}
