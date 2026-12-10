//! This host's name as the system gives it, with no program found on PATH: on Unix `gethostname` through libc, on
//! Windows what `%SystemRoot%\System32\hostname.exe` prints, run by that absolute path; parse_host_name judges it.
//! It holds the crate's one `gethostname` `unsafe` call: std has no gethostname, so the call goes through libc.
//! No unit test: it asks the real system. Covered by the crate's integration tests (tests/oplog/locks.rs):
//! the name equals what `hostname` prints (Unix), acquire on a fresh dir records this host, and stale takeover of a
//! dead pid on this host.

use super::{parse_host_name, LockError};

/// The name `gethostname` gives; HostUnknown when the call fails or the name is not one clean word.
#[cfg(unix)]
pub fn host_name() -> Result<String, LockError> {
    let mut buf = [0u8; 256];
    // SAFETY: the pointer and length describe `buf`, which is writable and outlives the call.
    if unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len()) } != 0 {
        return Err(LockError::HostUnknown(format!(
            "gethostname failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    parse_host_name(&buf[..end])
}

/// The name `hostname.exe` prints; HostUnknown when SystemRoot is not an absolute folder, the program cannot be run
/// or fails, or the name is not one clean word.
#[cfg(not(unix))]
pub fn host_name() -> Result<String, LockError> {
    let program = super::system32_program(std::env::var_os("SystemRoot").as_deref(), "hostname.exe").ok_or_else(|| {
        LockError::HostUnknown("SystemRoot is unset, empty or not absolute".to_string())
    })?;
    let out = std::process::Command::new(&program)
        .output()
        .map_err(|e| LockError::HostUnknown(format!("cannot run {}: {e}", program.display())))?;
    if !out.status.success() {
        return Err(LockError::HostUnknown(format!(
            "{} exited with {}: {}",
            program.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }
    parse_host_name(&out.stdout)
}
