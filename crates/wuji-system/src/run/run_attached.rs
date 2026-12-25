use super::child_end::child_end;
use std::ffi::OsString;
use std::io::{self, Write};
#[cfg(unix)]
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};

pub(crate) fn run_attached(
    program: &Path, argv: &[OsString], folder: &Path, input: Option<&[u8]>,
) -> io::Result<wuji_types::ChildEnd> {
    let mut child = Command::new(program)
        .args(argv)
        .current_dir(folder)
        .stdin(if input.is_some() { Stdio::piped() } else { Stdio::inherit() })
        .spawn()?;
    let written = match (input, child.stdin.take()) {
        (Some(bytes), Some(mut pipe)) => pipe.write_all(bytes),
        _ => Ok(()),
    };
    let status = child.wait()?;
    match written {
        Ok(()) => (),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => (),
        #[cfg(windows)]
        Err(error) if error.raw_os_error() == i32::try_from(windows_sys::Win32::Foundation::ERROR_NO_DATA).ok() => (),
        Err(error) => return Err(error),
    }
    #[cfg(unix)]
    let signal = status.signal();
    #[cfg(not(unix))]
    let signal = None;
    Ok(child_end(status.code(), signal))
}
