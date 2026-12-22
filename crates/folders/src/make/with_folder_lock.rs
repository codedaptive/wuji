use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::{LockName, PidProbe};

use super::{with_named_lock, FolderError};

pub(crate) fn with_folder_lock<T>(
    git: &Git,
    common: &Path,
    id: &str,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
    work: impl FnOnce() -> Result<T, FolderError>,
) -> Result<T, FolderError> {
    with_named_lock(git, common, &LockName::Folder(id.to_string()), key, folders_wait, pids, work)
}
