use folders::RemakeStopped;

use super::{folder_error_report, with_remade_lines};
use crate::lock::set_aside_lock_fault;
use crate::report::Report;

pub(crate) fn remake_stopped_report(sub: &str, stopped: RemakeStopped) -> Report {
    with_remade_lines(
        set_aside_lock_fault(&stopped.error).unwrap_or_else(|| folder_error_report(sub, &stopped.error)),
        &stopped.remade,
    )
}
