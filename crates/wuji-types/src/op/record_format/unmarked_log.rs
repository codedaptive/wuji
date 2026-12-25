use crate::{MarkedLog, ValuedLog, ValuedRecord};

pub fn unmarked_log(log: MarkedLog) -> ValuedLog {
    ValuedLog {
        records: log
            .records
            .into_iter()
            .map(|m| ValuedRecord {
                record: m.record,
                values: m.values,
            })
            .collect(),
        torn_lines: log.torn_lines,
    }
}
