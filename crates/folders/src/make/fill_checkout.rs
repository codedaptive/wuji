use std::path::Path;

use wuji_api::{FileSystem, GitFolder, LogOps};
use wuji_types::{sparse_paths, CheckoutRecord, FolderError, LockWait};

use super::fill_folder::fill_folder;
use super::{folder_id, read_checkout_read, with_folder_lock};

pub(crate) fn fill_checkout<G: GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    path: &Path,
    git_dir: &Path,
    key: &str,
    wait: LockWait<'_>,
) -> Result<CheckoutRecord, FolderError> {
    with_folder_lock(log, &folder_id(git_dir)?, key, wait, || {
        let record = read_checkout_read(fs, git_dir)?
            .ok_or_else(|| FolderError::RemovedMeanwhile { folder: path.to_path_buf() })?
            .record;
        fill_folder(git, path, &record.base, &sparse_paths(&record.paths, &[]).map_err(FolderError::Plan)?)?;
        Ok(record)
    })
}
