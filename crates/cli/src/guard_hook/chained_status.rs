//! chained_status: how the repository's own hook that `ccwuji guard-hook` ran ended. Pure; chained_status_tests.

use std::path::Path;
use std::process::ExitStatus;

use crate::report::{failure_report, Report};

/// The hook's exit code when it exited with one. Killed by a signal (unix): failure_report (exit 5) with the line
/// "the repository's own hook <path> was killed by signal <n>"; no code and no signal: failure_report with the line
/// "the repository's own hook <path> ended with no exit code".
pub fn chained_status(path: &Path, status: ExitStatus) -> Result<i32, Report> {
    if let Some(code) = status.code() {
        return Ok(code);
    }
    let what = match signal(status) {
        Some(signal) => format!("the repository's own hook {} was killed by signal {signal}", path.display()),
        None => format!("the repository's own hook {} ended with no exit code", path.display()),
    };
    Err(failure_report("guard-hook", &what))
}

#[cfg(unix)]
fn signal(status: ExitStatus) -> Option<i32> {
    std::os::unix::process::ExitStatusExt::signal(&status)
}

#[cfg(not(unix))]
fn signal(_status: ExitStatus) -> Option<i32> {
    None
}
