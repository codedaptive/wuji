//! The report of an op log refusal: the op log's own lock is lock_report's, so a held lock is busy without the op log's text.
//! Shell API: locked_act_waiting and locked_pair_act call it for recover's and the op log's errors.

use wuji_types::OplogError;

use super::lock_report;
use crate::report::{failure_report, Report};

/// Lock: lock_report(verb, lock), so a held op log lock is busy (exit 4) naming its holder. Every other variant:
/// failure_report with the op log's own text.
pub(crate) fn oplog_report(verb: &str, error: &OplogError) -> Report {
    match error {
        OplogError::Lock(lock) => lock_report(verb, lock),
        other => failure_report(verb, &other.to_string()),
    }
}
