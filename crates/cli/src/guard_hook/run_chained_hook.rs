use std::io::{Error, ErrorKind, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use wuji_api::FileSystem;
use wuji_types::GuardVerdict;

use super::{chained_status, guard_hook_report, hook_interpreter, CHAINED_EXIT};
use crate::path::first_on_path;
use verbs::report::{failure_report, Report};

pub fn run_chained_hook(path: &Path, args: &[String], input: Option<&[u8]>, fs: &dyn FileSystem) -> Report {
    match run(path, args, input, fs).and_then(|status| chained_status(path, status)) {
        Ok(code) => {
            let _ = CHAINED_EXIT.set(code);
            guard_hook_report(&GuardVerdict::Allow)
        }
        Err(report) => report,
    }
}

fn run(path: &Path, args: &[String], input: Option<&[u8]>, fs: &dyn FileSystem) -> Result<ExitStatus, Report> {
    let cannot = |error: Error| {
        failure_report("guard-hook", &format!("could not run the repository's own hook {}: {error}", path.display()))
    };
    let stdin = if input.is_some() { Stdio::piped() } else { Stdio::inherit() };
    let mut child = hook_command(path, fs).map_err(cannot)?.args(args).stdin(stdin).spawn().map_err(cannot)?;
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

fn hook_command(path: &Path, fs: &dyn FileSystem) -> std::io::Result<Command> {
    if cfg!(windows) {
        let bytes = fs.read(path)?.ok_or_else(|| Error::from(ErrorKind::NotFound))?;
        if let Some(name) = hook_interpreter(&bytes[..bytes.len().min(100)]) {
            let found = first_on_path(&name, std::env::var_os("PATH").as_deref(), &std::env::current_dir()?);
            let mut command = found.map_or_else(|| Command::new(&name), Command::new);
            command.arg(path);
            return Ok(command);
        }
    }
    Ok(Command::new(path))
}
