use std::path::{Path, PathBuf};

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{Oid, Worktree};

use crate::make::{not_a_folder, read_folder_record, FolderError};
use crate::record::FolderRecord;

pub(crate) fn folder_state<G: GitRepo + GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    worktree: &Worktree,
    admin_dir: &Path,
    gone: bool,
) -> Result<(String, Oid, FolderRecord), FolderError> {
    let (head, tip, record_dir): (_, _, PathBuf) = if gone {
        (worktree.branch.clone(), worktree.head.clone(), admin_dir.to_path_buf())
    } else {
        let (head, tip) = git.head(folder).map_err(FolderError::Git)?;
        (head, tip, git.git_dir(folder).map_err(FolderError::Git)?)
    };
    let head = head.ok_or_else(|| not_a_folder(folder, "its HEAD names no branch"))?;
    let tip = tip.ok_or_else(|| not_a_folder(folder, "its branch has no commit"))?;
    let record = read_folder_record(fs, &record_dir)?.ok_or_else(|| not_a_folder(folder, "a worktree with no Wuji folder record"))?;
    Ok((head, tip, record))
}
