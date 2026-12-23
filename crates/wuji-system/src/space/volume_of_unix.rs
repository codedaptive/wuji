use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub(crate) fn volume_of(path: &Path) -> std::io::Result<u64> {
    Ok(std::fs::symlink_metadata(path)?.dev())
}
