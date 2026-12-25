use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};

pub(super) fn group_command(program: &Path, argv: &[OsString], folder: &Path) -> Command {
    let mut command = Command::new(program);
    command.args(argv).current_dir(folder).stdin(Stdio::null()).stdout(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    command
}
