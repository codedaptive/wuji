use wuji_types::LockError;

use super::{lock_report, scoped_lock_report};
use crate::report::Report;

pub(crate) fn busy_lock_report(verb: &str, error: &LockError, scope: &str) -> Report {
    match error {
        LockError::Held { .. } | LockError::TakeoverInProgress { .. } | LockError::Contended { .. } => {
            let mut report = scoped_lock_report(verb, error, scope);
            report.lines.rotate_left(1);
            report
        }
        other => lock_report(verb, other),
    }
}
