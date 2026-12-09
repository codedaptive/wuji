//! chain_file_runnable: whether git would run a chain file. It reads the filesystem, so it has no sibling unit test;
//! tests/guard_zit/chain.rs runs it on real files.

use std::fs;
use std::path::Path;

/// True for a regular file, or a symlink to one, that git would run: with an exec bit on unix, any such file
/// elsewhere. A missing file or a broken symlink is false.
pub fn chain_file_runnable(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|meta| meta.is_file() && executable(&meta))
}

#[cfg(unix)]
fn executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn executable(_meta: &fs::Metadata) -> bool {
    true
}
