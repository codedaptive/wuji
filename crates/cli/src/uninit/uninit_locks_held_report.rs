use wuji_types::LockError;

use super::{uninit_steps_lines, UninitRemoval};
use verbs::lock::lock_report_ran;
use verbs::report::Report;

pub fn uninit_locks_held_report(removal: &UninitRemoval, error: &LockError) -> Report {
    let mut report = lock_report_ran("uninit", error, "");
    report.lines.extend(uninit_steps_lines(removal, "; the state is kept"));
    report
}
