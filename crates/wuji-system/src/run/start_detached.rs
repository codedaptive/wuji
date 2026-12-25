use super::group_command::group_command;
use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::Stdio;

pub(crate) fn start_detached(program: &Path, argv: &[OsString], folder: &Path) -> io::Result<()> {
    let mut command = group_command(program, argv, folder);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use windows_sys::Win32::System::Threading::{CREATE_NEW_PROCESS_GROUP, DETACHED_PROCESS};
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.stderr(Stdio::null()).spawn().map(drop)
}
