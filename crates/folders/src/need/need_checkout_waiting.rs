use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo, LogOps};
use wuji_types::{sparse_paths, CheckoutRecord, FolderError, LockWait, PlanError};

use super::add_checkout_paths;
use crate::make::{
    folder_id, git_cone, not_a_folder, read_checkout_read, with_folder_lock, with_folders_lock, write_checkout_record,
};
use crate::plan::is_whole;
use crate::record::CheckoutRead;

pub fn need_checkout_waiting<G: GitRepo + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    paths: &[String],
    wait: LockWait<'_>,
) -> Result<CheckoutRecord, FolderError> {
    let clean = paths_in_order(paths).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let key = format!("folders:need:{}", git_dir.display());
    let (record, added) = with_folders_lock(log, &key, wait, || {
        let read = read_checkout_read(fs, &git_dir)?
            .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji checkout record"))?;
        let (record, added) = add_checkout_paths(&read.record, &clean);
        let updated = CheckoutRead { record, ..read };
        if !added.is_empty() {
            write_checkout_record(fs, &git_dir, &updated)?;
        }
        Ok((updated.record, added))
    })?;
    let key = format!("folder:need:{}", git_dir.display());
    with_folder_lock(log, &folder_id(&git_dir)?, &key, wait, || {
        if added.is_empty() || !git.is_sparse(folder).map_err(FolderError::Git)? {
            return Ok(());
        }
        if is_whole(&added) {
            return git.sparse_off(folder).map_err(FolderError::Git);
        }
        let cone = git_cone(git, folder, &record.base, &added)?;
        if cone.is_empty() {
            return Ok(());
        }
        git.sparse_add(folder, &cone).map_err(FolderError::Git)
    })?;
    Ok(record)
}

fn paths_in_order(paths: &[String]) -> Result<Vec<String>, PlanError> {
    if paths.len() <= 1 {
        return sparse_paths(paths, &[]);
    }
    let mut clean = Vec::with_capacity(paths.len());
    for path in paths {
        clean.extend(sparse_paths(std::slice::from_ref(path), &[])?);
    }
    Ok(clean)
}
