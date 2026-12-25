use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo, LogOps};

use super::{add_needed, append_need_line, need_paths, need_record_for, read_need_log};
use wuji_types::{FolderError, LockWait, Needed};
use crate::make::{
    git_cone, not_a_folder, read_record_and_partners, with_folder_record, with_folders_lock, write_folder_record,
};
use crate::record::RecordRead;

pub fn need_waiting<G: GitRepo + GitFolder + ?Sized, L: LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    folder: &Path,
    paths: &[String],
    actor: &str,
    wait: LockWait<'_>,
) -> Result<Needed, FolderError> {
    let clean = need_paths(paths).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    let key = format!("folders:need:{}", git_dir.display());
    let added = with_folders_lock(log, &key, wait, || {
        let read = read_record_and_partners(fs, &git_dir)?
            .ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
        let mut record = read.record.clone();
        let mut added = Vec::new();
        for path in &clean {
            if let Some(new) = add_needed(&record, path) {
                record = new;
                added.push(path.clone());
            }
        }
        if !added.is_empty() {
            write_folder_record(fs, &git_dir, &RecordRead { record: record.clone(), ..read })?;
        }
        let logged = if added.len() < clean.len() { read_need_log(fs, &common)?.records } else { Vec::new() };
        let now = log.unix_now();
        for path in &clean {
            if added.contains(path)
                || !logged.iter().any(|r| r.zone == record.zone && r.request == record.request && &r.path == path)
            {
                append_need_line(fs, &common, &need_record_for(&record, path, actor, now))?;
            }
        }
        Ok(added)
    })?;
    let key = format!("folder:need:{}", git_dir.display());
    with_folder_record(log, fs, folder, &git_dir, &key, wait, |read| {
        let record = read.record;
        if !git.is_sparse(folder).map_err(FolderError::Git)? {
            return Ok(Needed { record, added });
        }
        let cone = git_cone(git, folder, &record.base, &record.needed_paths)?;
        if !cone.is_empty() {
            git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
        }
        Ok(Needed { record, added })
    })
}
