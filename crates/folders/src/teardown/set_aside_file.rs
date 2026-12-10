//! set_aside_file: the record file of a folder set aside (SPEC-folders WO-folders-8 "Set aside").
//! Pure; set_aside_file_tests covers it.

use std::path::{Path, PathBuf};

/// `<common>/wuji/set-aside/<name>`: the file that names the folder set aside under `name`, so sweep_set_aside can
/// delete it when the teardown did not.
pub(crate) fn set_aside_file(common: &Path, name: &str) -> PathBuf {
    common.join("wuji").join("set-aside").join(name)
}
