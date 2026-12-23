use std::path::Path;

use folders::AttemptsStopped;

use super::{folder_error_report, with_checkout_lines};
use crate::report::Report;

pub(crate) fn attempts_stopped_report(dir: &Path, stopped: &AttemptsStopped) -> Report {
    with_checkout_lines(
        folder_error_report("attempts", &stopped.refusal),
        dir,
        &stopped.refusal,
        &stopped.checkouts,
    )
}
