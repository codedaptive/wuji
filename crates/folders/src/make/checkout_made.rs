use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::fill_folder::fill_folder;
use super::refill_folder::refill_folder;
use super::{with_folder_record, FolderError, MadeFolder};
use crate::record::FolderRecord;

pub(crate) fn checkout_made(
    git: &Git,
    common: &Path,
    path: &Path,
    made: &MadeFolder,
    key: &str,
    folders_wait: Duration,
    pids: &dyn PidProbe,
) -> Result<FolderRecord, FolderError> {
    with_folder_record(git, common, path, &made.git_dir, key, folders_wait, pids, |read| {
        if made.refill {
            return refill_folder(git, path, read.record);
        }
        fill_folder(git, path, &read.record)?;
        Ok(read.record)
    })
}
