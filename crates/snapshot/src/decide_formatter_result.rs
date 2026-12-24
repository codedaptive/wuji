use crate::formatter_result::FormatterResult;
use wuji_types::GroupRunEnd;

pub(crate) fn decide_formatter_result(end: GroupRunEnd) -> FormatterResult {
    match end {
        GroupRunEnd::Exited { code: Some(0), .. } => FormatterResult::Formatted,
        GroupRunEnd::Exited { code, stderr } => FormatterResult::Failed { code, stderr },
        GroupRunEnd::TimedOut { limit, stderr } => FormatterResult::TimedOut { limit, stderr },
        GroupRunEnd::SpawnFailed { error } => FormatterResult::SpawnFailed { error },
    }
}
