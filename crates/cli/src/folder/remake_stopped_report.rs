use wuji_types::RemakeStopped;

use super::with_remade_lines;
use verbs::folder::folder_error_report;
use verbs::lock::set_aside_lock_fault;
use verbs::report::Report;

pub(crate) fn remake_stopped_report(sub: &str, stopped: RemakeStopped) -> Report {
    with_remade_lines(
        set_aside_lock_fault(&stopped.error).unwrap_or_else(|| folder_error_report(sub, &stopped.error)),
        &stopped.remade,
    )
}
