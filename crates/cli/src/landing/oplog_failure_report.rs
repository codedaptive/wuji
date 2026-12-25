use wuji_types::OplogError;

use super::{git_failure_line, protected_refusal};
use verbs::lock::lock_report;
use verbs::report::{failure_report, Report};

pub(crate) fn oplog_failure_report(verb: &str, error: &OplogError) -> Report {
    match error {
        OplogError::Lock(lock) => lock_report(verb, lock),
        OplogError::Protected { refname, current, new, by } => {
            protected_refusal(verb, refname, current.as_ref(), new, by)
        }
        OplogError::Git(git) => {
            let mut report = failure_report(verb, "git failed inside the op log");
            report.lines.push(git_failure_line(git));
            report
        }
        _ => failure_report(verb, "the op log could not be read or written"),
    }
}
