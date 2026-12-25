use wuji_system::System;
use std::path::PathBuf;

use folders::make::read_folder_record;
use folders::{folder_presence, FolderRecord};
use gitio::Git;

use super::skip_gone_folder;

pub(crate) fn read_folder_records(
    git: &Git,
    stop: impl Fn(&FolderRecord) -> bool,
) -> Result<Vec<(PathBuf, PathBuf, FolderRecord)>, String> {
    let worktrees = git.worktree_list().map_err(|_| "git could not list the repository's worktrees".to_string())?;
    let mut records = Vec::new();
    for worktree in worktrees.into_iter().filter(|worktree| !worktree.bare && !worktree.prunable) {
        let folder = worktree.path.display().to_string();
        let read = git
            .git_dir(&worktree.path)
            .map_err(|_| format!("git could not find the git dir of {folder}"))
            .and_then(|git_dir| match read_folder_record(&System, &git_dir) {
                Ok(record) => Ok(record.map(|record| (git_dir, record))),
                Err(_) => Err(format!("the folder record of {folder} cannot be read")),
            });
        match skip_gone_folder(read, || folder_presence(git, &System, &worktree)) {
            Ok(Some((git_dir, record))) => {
                let stops = stop(&record);
                records.push((worktree.path, git_dir, record));
                if stops {
                    break;
                }
            }
            Ok(None) => {}
            Err(what) => return Err(what),
        }
    }
    Ok(records)
}
