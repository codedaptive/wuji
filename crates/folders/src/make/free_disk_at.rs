use std::path::Path;
use wuji_api::FileSystem;

use super::FolderError;

pub(crate) fn free_disk_at(fs: &dyn FileSystem, path: &Path) -> Result<u64, FolderError> {
    let probe = path
        .ancestors()
        .find(|p| matches!(fs.entry(p), Ok(Some(_))))
        .unwrap_or(Path::new("."));
    fs.free_bytes(probe).map_err(|e| FolderError::DiskProbe {
        path: probe.to_path_buf(),
        reason: format!("statvfs on {}: {e}", probe.display()),
    })
}
