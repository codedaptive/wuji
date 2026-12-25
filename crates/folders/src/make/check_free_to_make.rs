use wuji_api::GitFolder;
use wuji_types::FolderError;

use super::{branch_holder, free_disk_at, FolderSetup};
use crate::plan::floor_check;

pub(crate) fn check_free_to_make<G: GitFolder + ?Sized>(
    setup: &FolderSetup<'_, G>,
    branch: &str,
) -> Result<(), FolderError> {
    let worktrees = setup.git.worktree_list().map_err(FolderError::Git)?;
    if let Some(path) = branch_holder(setup.fs, &worktrees, &format!("refs/heads/{branch}"), &setup.path) {
        return Err(FolderError::BranchCheckedOut {
            branch: branch.to_string(),
            path,
        });
    }
    floor_check(free_disk_at(setup.fs, &setup.path)?, setup.floor_bytes, &setup.sweep).map_err(FolderError::BelowFloor)
}
