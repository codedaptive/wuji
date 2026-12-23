use wuji_api::{GitFolder, GitRepo};

use super::{branch_holder, existing_folder, free_disk_at, repeat_decision, FolderError, FolderSetup, Repeat};
use crate::plan::floor_check;
use crate::record::FolderRecord;

pub(crate) fn check_before_make<G: GitRepo + GitFolder + ?Sized>(
    setup: &FolderSetup<'_, G>,
    wanted: &FolderRecord,
    branch: &str,
) -> Result<Option<FolderRecord>, FolderError> {
    let git = setup.git;
    if let Some(existing) = existing_folder(git, setup.fs, &setup.path)? {
        return match repeat_decision(wanted, &existing) {
            Repeat::Same => Ok(Some(existing)),
            Repeat::Different => Err(FolderError::DifferentFolder {
                path: setup.path.clone(),
                existing,
            }),
        };
    }
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    if let Some(path) = branch_holder(setup.fs, &worktrees, &format!("refs/heads/{branch}"), &setup.path) {
        return Err(FolderError::BranchCheckedOut {
            branch: branch.to_string(),
            path,
        });
    }
    floor_check(free_disk_at(setup.fs, &setup.path)?, setup.floor_bytes, &setup.sweep)
        .map_err(FolderError::BelowFloor)?;
    Ok(None)
}
