use std::ffi::OsStr;
use std::path::{Path, PathBuf};

#[cfg_attr(unix, allow(dead_code))]
pub(crate) fn system32_program(system_root: Option<&OsStr>, name: &str) -> Option<PathBuf> {
    let root = Path::new(system_root?);
    root.is_absolute().then(|| root.join("System32").join(name))
}
