//! volume_of on Unix: the device id (`st_dev`) of a path, read with lstat.
//! No unit test: it asks the filesystem. Covered by the ZITs in tests/folders/presence.rs.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// lstat's `st_dev`, so a symlink answers with its own volume, not its target's.
pub(crate) fn volume_of(path: &Path) -> std::io::Result<u64> {
    Ok(std::fs::symlink_metadata(path)?.dev())
}
