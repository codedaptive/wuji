use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::refill_cone::refill_cone;
use super::skip_refill::skip_refill;
use super::{git_cone, read_record_and_partners, with_folder_record, with_folders_lock, write_folder_record, zone_paths_record, FolderError};
use crate::plan::{is_whole, zone_sparse_paths};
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
    with_folders_lock(git, &common, &format!("folders:zone-paths:{}", git_dir.display()), folders_wait, pids, || {
        let read = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        })?;
        let record = zone_paths_record(folder, &read.record, &cone)?;
        if skip_refill(&git.status_paths(folder).map_err(FolderError::Git)?) {
            return Err(FolderError::NotSaved {
                path: folder.to_path_buf(),
            });
        }
        if record != read.record {
            write_folder_record(&git_dir, &RecordRead { record, ..read })?;
        }
        Ok(())
    })?;
    with_folder_record(
        git,
        &common,
        folder,
        &git_dir,
        &format!("folder:zone-paths:{}", git_dir.display()),
        folders_wait,
        pids,
        |read| {
            let cone = refill_cone(&read.record)?;
            if is_whole(&cone) {
                git.sparse_off(folder).map_err(FolderError::Git)?;
            } else {
                git.sparse_set(folder, &git_cone(git, folder, &read.record.base, &cone)?)
                    .map_err(FolderError::Git)?;
            }
            Ok(read.record)
        },
    )
}
