//! set_aside_path: where a teardown sets a present folder aside (SPEC-folders WO-folders-8 "Set aside").
//! Pure; set_aside_path_tests covers it.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The sibling of `root` named `.<root's file name>.wuji-set-aside.<name>`, so a rename to it stays on the root's
/// volume.
pub(crate) fn set_aside_path(root: &Path, name: &str) -> PathBuf {
    let mut file_name = OsString::from(".");
    file_name.push(root.file_name().unwrap_or_default());
    file_name.push(".wuji-set-aside.");
    file_name.push(name);
    root.with_file_name(file_name)
}
