use std::path::PathBuf;

use wuji_api::{FoldersOps, GitFolder, GitRepo};
use wuji_types::FolderRecord;

use super::skip_gone_folder;

pub fn read_folder_records<G, F>(
    git: &G,
    folders: &F,
    stop: impl Fn(&FolderRecord) -> bool,
) -> Result<Vec<(PathBuf, PathBuf, FolderRecord)>, String>
where
    G: GitFolder + GitRepo + ?Sized,
    F: FoldersOps + ?Sized,
{
    let worktrees = git.worktree_list().map_err(|_| "git could not list the repository's worktrees".to_string())?;
    let mut records = Vec::new();
    for worktree in worktrees.into_iter().filter(|worktree| !worktree.bare && !worktree.prunable) {
        let folder = worktree.path.display().to_string();
        let read = git
            .git_dir(&worktree.path)
            .map_err(|_| format!("git could not find the git dir of {folder}"))
            .and_then(|git_dir| match folders.read_folder_record(&git_dir) {
                Ok(record) => Ok(record.map(|record| (git_dir, record))),
                Err(_) => Err(format!("the folder record of {folder} cannot be read")),
            });
        match skip_gone_folder(read, || folders.folder_presence(&worktree)) {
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
