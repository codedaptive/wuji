use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use wuji_types::GuardVerdict;

use super::{chained_status, guard_hook_report, hook_interpreter, CHAINED_EXIT};
use crate::path::first_on_path;
use verbs::report::{failure_report, Report};

pub fn run_chained_hook(path: &Path, args: &[String], input: Option<&[u8]>) -> Report {
    match run(path, args, input).and_then(|status| chained_status(path, status)) {
        Ok(code) => {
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
    let mut child = hook_command(path).map_err(cannot)?.args(args).stdin(stdin).spawn().map_err(cannot)?;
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

fn hook_command(path: &Path) -> std::io::Result<Command> {
    if cfg!(windows) {
        let mut head = Vec::new();
        File::open(path)?.take(100).read_to_end(&mut head)?;
        if let Some(name) = hook_interpreter(&head) {
            let found = first_on_path(&name, std::env::var_os("PATH").as_deref(), &std::env::current_dir()?);
            let mut command = found.map_or_else(|| Command::new(&name), Command::new);
            command.arg(path);
            return Ok(command);
        }
    }
    Ok(Command::new(path))
}
