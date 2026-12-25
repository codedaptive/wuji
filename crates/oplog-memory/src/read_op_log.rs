use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{OpLog, OplogError};

pub(crate) fn read_op_log<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<OpLog, OplogError> {
    log.check_failure("read_op_log")?;
    Ok(OpLog {
        records: log.lock().records.iter().map(|entry| entry.record.clone()).collect(),
        torn_lines: vec![],
    })
}
