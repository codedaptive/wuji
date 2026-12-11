//! start_mootx01: starts mootx01 and leaves it (SPEC-cli 01, "The MOOT-aware mode", "How it reaches MOOT").
//! No unit test: it starts a process; the integration target crates/cli/tests/moot_runs covers it with a fake
//! mootx01 that writes its arguments to a file.

use std::path::Path;
use std::process::{Command, Stdio};

/// Windows' DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP: no console of ours, and a Ctrl+C to us does not reach it.
#[cfg(windows)]
const DETACHED_NEW_GROUP: u32 = 0x0000_0008 | 0x0000_0200;

/// Starts `program` with `args`, no shell, stdin, stdout and stderr null, in a process group of its own (on Windows
/// detached, in a new process group). The child is dropped, never waited for or read, so the verb waits for nothing
/// mootx01 does; a start that fails is dropped with no line.
pub fn start_mootx01(program: &Path, args: &[String]) {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, DETACHED_NEW_GROUP);
    let _ = command.spawn();
}
