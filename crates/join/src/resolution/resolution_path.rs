//! resolution_path: where one remembered-resolutions store entry lives. resolution_path_tests covers it.

use std::path::{Path, PathBuf};

/// `<common_dir>/wuji/resolutions/<name>`: the store sits in the git directory every worktree shares, so a
/// resolution recorded in one request folder is found from any other.
pub(crate) fn resolution_path(common_dir: &Path, name: &str) -> PathBuf {
    common_dir.join("wuji").join("resolutions").join(name)
}
