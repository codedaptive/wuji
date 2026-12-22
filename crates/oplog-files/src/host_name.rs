use super::{parse_host_name, LockError};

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
