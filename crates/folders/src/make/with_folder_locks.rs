use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{with_folder_lock, FolderError};

pub(crate) fn with_folder_locks<T>(
    git: &Git,
    common: &Path,
    ids: &[String],
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    let Some((id, remaining)) = ids.split_first() else {
        return work();
    };
    with_folder_lock(git, common, id, key, folders_wait, pids, || {
        with_folder_locks(git, common, remaining, key, folders_wait, pids, work)
    })
}
