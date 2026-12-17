use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{narrow_cone, same_cone, sparse_listed, ConeSet};
use crate::make::{folder_id, git_cone, read_record_and_partners, with_folder_lock, FolderError};
use crate::plan::is_whole;

pub fn narrow_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<ConeSet, FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let id = folder_id(&git_dir)?;
    with_folder_lock(git, &common, &id, &format!("folder:narrow:{id}"), folders_wait, pids, || {
        let record = read_record_and_partners(&git_dir)?
            .ok_or_else(|| FolderError::NotAFolder {
                path: folder.to_path_buf(),
                reason: "a worktree with no Wuji folder record".to_string(),
            })?
            .record;
        let wanted = narrow_cone(folder, &record, paths)?;
        let sparse = git.is_sparse(folder).map_err(FolderError::Git)?;
        if is_whole(&wanted) {
            if sparse {
                git.sparse_off(folder).map_err(FolderError::Git)?;
            }
            return Ok(ConeSet { paths: vec![".".to_string()], changed: sparse });
        }
        let cone = git_cone(git, folder, &record.base, &wanted)?;
        if sparse {
            let listed = sparse_listed(git, folder)?;
            if same_cone(&listed, &cone) {
                return Ok(ConeSet { paths: listed, changed: false });
            }
        }
        git.sparse_set(folder, &cone).map_err(FolderError::Git)?;
        Ok(ConeSet { paths: sparse_listed(git, folder)?, changed: true })
    })
}
