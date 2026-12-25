//! run_chained_hook: runs the repository's own hook that `ccwuji guard-hook` chains to. It spawns a process, so it
//! has no unit test; crates/cli/tests/guard_runs/guard_chain.rs runs it through the binary: the hook's words, input,
//! output and exit code passed through for an allowed reference-transaction and for another hook, and a hook killed
//! by a signal reported as a failure. A hook that cannot be started is not covered there.

use std::io::{ErrorKind, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use wuji_types::GuardVerdict;

use super::{chained_status, guard_hook_report, CHAINED_EXIT};
use verbs::report::{failure_report, Report};

/// Runs `path` with `args` in the current directory, its stdout and stderr the binary's own. With `input`, its stdin
/// is a pipe given those bytes and then closed (a hook that exits without reading them is not an error); without,
/// it reads the binary's stdin. A hook that exited with a code sets CHAINED_EXIT to it and gives the silent allow
/// report, so the binary prints nothing and exits with that code. A hook that cannot be started or waited for, or
/// whose input cannot be written, is failure_report (exit 5); one that ended without a code is chained_status's.
pub fn run_chained_hook(path: &Path, args: &[String], input: Option<&[u8]>) -> Report {
    match run(path, args, input).and_then(|status| chained_status(path, status)) {
        Ok(code) => {
            // Set at most once: the binary runs one chained hook per process.
            let _ = CHAINED_EXIT.set(code);
            guard_hook_report(&GuardVerdict::Allow)
        }
        Err(report) => report,
    }
}

fn run(path: &Path, args: &[String], input: Option<&[u8]>) -> Result<ExitStatus, Report> {
    let cannot = |error: std::io::Error| {
        failure_report("guard-hook", &format!("could not run the repository's own hook {}: {error}", path.display()))
    };
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::inherit() };
    let mut child = Command::new(path).args(args).stdin(stdin).spawn().map_err(cannot)?;
    // The pipe is dropped, and so closed, at the end of this statement, before the wait.
    let written = match (input, child.stdin.take()) {
        (Some(bytes), Some(mut pipe)) => match pipe.write_all(bytes) {
            Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
            _ => Ok(()),
        },
        _ => Ok(()),
    };
    let status = child.wait().map_err(cannot)?;
    written.map_err(cannot)?;
    Ok(status)
}
