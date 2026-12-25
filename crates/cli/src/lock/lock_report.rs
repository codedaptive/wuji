use wuji_types::LockError;

use super::lock_report_ran;
use crate::report::Report;

pub fn lock_report(verb: &str, error: &LockError) -> Report {
    lock_report_ran(verb, error, "; nothing ran")
}
