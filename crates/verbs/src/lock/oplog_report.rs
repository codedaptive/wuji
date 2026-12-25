use wuji_types::OplogError;

use super::lock_report;
use crate::report::{failure_report, Report};

pub fn oplog_report(verb: &str, error: &OplogError) -> Report {
    match error {
        OplogError::Lock(lock) => lock_report(verb, lock),
        other => failure_report(verb, &other.to_string()),
    }
}
