use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::skip_refill::skip_refill;
use super::{
    not_a_folder, read_record_and_partners, set_zone_cone, with_folder_record, with_folders_lock,
    write_folder_record, zone_paths_record, FolderError,
};
use crate::plan::zone_sparse_paths;
use crate::record::{FolderRecord, RecordRead};

pub fn set_zone_paths_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let cone = zone_sparse_paths(paths, &[]).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let key = format!("folders:zone-paths:{}", git_dir.display());
    with_folders_lock(git, &common, &key, folders_wait, pids, || {
        let read = read_record_and_partners(&git_dir)?
            .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
        let record = zone_paths_record(folder, &read.record, &cone)?;
        if skip_refill(&git.status_paths(folder).map_err(FolderError::Git)?) {
            return Err(FolderError::NotSaved { path: folder.to_path_buf() });
        }
        if record != read.record {
            write_folder_record(&git_dir, &RecordRead { record, ..read })?;
        }
        Ok(())
    })?;
    let key = format!("folder:zone-paths:{}", git_dir.display());
    with_folder_record(git, &common, folder, &git_dir, &key, folders_wait, pids, |read| {
        set_zone_cone(git, folder, &read.record, None)?;
        Ok(read.record)
    })
}
