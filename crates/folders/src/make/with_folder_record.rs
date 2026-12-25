use std::path::Path;

use wuji_api::{FileSystem, LogOps};

use super::{folder_id, read_record_and_partners, with_folder_lock};
use wuji_types::{FolderError, LockWait};
use crate::record::RecordRead;

#[allow(clippy::too_many_arguments)]
pub(crate) fn with_folder_record<T, L: LogOps>(
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    git_dir: &Path,
    key: &str,
    wait: LockWait<'_>,
    work: impl FnOnce(RecordRead) -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_folder_lock(log, &folder_id(git_dir)?, key, wait, || {
        let read = read_record_and_partners(fs, git_dir)?.ok_or_else(|| FolderError::RemovedMeanwhile {
            folder: folder.to_path_buf(),
        })?;
        work(read)
    })
}
