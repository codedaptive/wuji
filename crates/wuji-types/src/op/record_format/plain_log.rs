use crate::{OpLog, ValuedLog};

pub fn plain_log(log: ValuedLog) -> OpLog {
    OpLog {
        records: log.records.into_iter().map(|v| v.record).collect(),
        torn_lines: log.torn_lines,
    }
}
