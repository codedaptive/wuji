//! Where a Windows system program lives: `%SystemRoot%\System32\<name>`, so a probe runs it by absolute path and
//! never finds a program on PATH. Compiled on every platform so its unit test runs everywhere; only Windows calls it.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// `<system_root>\System32\<name>`, or None when `system_root` is unset, empty or not absolute: a relative root
/// would be looked up from the current folder, which is no better than PATH.
#[cfg_attr(unix, allow(dead_code))] // only the Windows probes call it
pub(crate) fn system32_program(system_root: Option<&OsStr>, name: &str) -> Option<PathBuf> {
    let root = Path::new(system_root?);
    root.is_absolute().then(|| root.join("System32").join(name))
}
