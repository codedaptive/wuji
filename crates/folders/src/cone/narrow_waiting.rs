use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo, LogOps};

use super::{narrow_cone, same_cone, sparse_listed};
use wuji_types::{ConeSet, FolderError, ListedRecord, LockWait};
use crate::make::{folder_id, git_cone, not_a_folder, read_listed_record, with_folder_lock};
use crate::plan::is_whole;

pub fn narrow_waiting<G: GitRepo + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    paths: &[String],
    wait: LockWait<'_>,
) -> Result<ConeSet, FolderError> {
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let id = folder_id(&git_dir)?;
    with_folder_lock(log, &id, &format!("folder:narrow:{id}"), wait, || {
        let (record, _) = read_listed_record(fs, &git_dir)?
            .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
        let wanted = narrow_cone(folder, &record, paths)?;
        let sparse = git.is_sparse(folder).map_err(FolderError::Git)?;
        if is_whole(&wanted) {
            if sparse {
                git.sparse_off(folder).map_err(FolderError::Git)?;
            }
            return Ok(ConeSet { paths: vec![".".to_string()], changed: sparse });
        }
        let base = match &record {
            ListedRecord::Folder(record) => &record.base,
            ListedRecord::Checkout(record) => &record.base,
        };
        let cone = git_cone(git, folder, base, &wanted)?;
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
