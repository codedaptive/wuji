use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{folder_id, read_record_and_partners, with_folder_lock, FolderError};
use crate::record::RecordRead;

#[allow(clippy::too_many_arguments)]
pub(crate) fn with_folder_record<T>(
    git: &Git,
    common: &Path,
    folder: &Path,
    git_dir: &Path,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce(RecordRead) -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_folder_lock(git, common, &folder_id(git_dir)?, key, folders_wait, pids, || {
        let read = read_record_and_partners(git_dir)?.ok_or_else(|| FolderError::RemovedMeanwhile {
            folder: folder.to_path_buf(),
        })?;
        work(read)
    })
}
