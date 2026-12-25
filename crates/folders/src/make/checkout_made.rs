use std::path::Path;

use wuji_api::{FileSystem, GitFolder, LogOps};

use super::fill_folder::fill_folder;
use super::refill_folder::refill_folder;
use super::{refill_cone, with_folder_record, MadeFolder};
use wuji_types::{FolderError, FolderRecord, LockWait};

#[allow(clippy::too_many_arguments)]
pub(crate) fn checkout_made<G: GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    path: &Path,
    made: &MadeFolder,
    key: &str,
    wait: LockWait<'_>,
) -> Result<FolderRecord, FolderError> {
    with_folder_record(log, fs, path, &made.git_dir, key, wait, |read| {
        if made.refill {
            return refill_folder(git, path, read.record);
        }
        fill_folder(git, path, &read.record.base, &refill_cone(&read.record)?)?;
        Ok(read.record)
    })
}
