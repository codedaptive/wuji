use crate::LogMemory;
use wuji_api::{GitHistory, GitRefs};
use wuji_types::{OplogError, ValuedLog, ValuedRecord};

pub(crate) fn read_valued_log<G: ?Sized + GitRefs + GitHistory>(
    log: &LogMemory<'_, G>,
) -> Result<ValuedLog, OplogError> {
    log.check_failure("read_valued_log")?;
    Ok(ValuedLog {
        records: log.lock().records.iter().map(|entry| ValuedRecord {
            record: entry.record.clone(), values: entry.values.clone(),
        }).collect(),
        torn_lines: vec![],
    })
}
