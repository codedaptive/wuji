use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{FolderError, FolderRecord, Oid, Worktree};

use crate::make::required_record;
use crate::teardown::folder_head;

pub(crate) fn folder_state<G: GitRepo + GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    folder: &Path,
    worktree: &Worktree,
    admin_dir: &Path,
    gone: bool,
) -> Result<(String, Oid, FolderRecord), FolderError> {
    let record_dir = if gone { admin_dir.to_path_buf() } else { git.git_dir(folder).map_err(FolderError::Git)? };
    let record = required_record(fs, &record_dir, folder)?.record;
    let (head, tip) = folder_head(git, folder, worktree, gone)?;
    Ok((head, tip, record))
}
