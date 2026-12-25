use crate::candidate_size::candidate_size;
use wuji_types::SnapshotError;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;

pub(crate) fn file_size(fs: &dyn FileSystem, folder: &Path, path: &Path) -> Result<Option<u64>, SnapshotError> {
    let found = match fs.entry(&folder.join(path)) {
        Ok(None) => return Ok(None),
        Ok(Some(entry)) => Ok((entry.kind == FsEntryKind::Folder, entry.len)),
        Err(error) => Err(error),
    };
    candidate_size(found)
        .map_err(|error| SnapshotError::FileSize { path: path.to_path_buf(), error })
}
