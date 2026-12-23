use wuji_system::System;
use folders::make::read_folder_record;
use gitio::Git;

use super::FolderOnRef;

pub fn folders_on_refs(git: &Git, refs: &[String]) -> Result<Vec<FolderOnRef>, String> {
    let mut found = Vec::new();
    for worktree in git.worktree_list().map_err(|error| error.to_string())? {
        if worktree.bare || worktree.prunable {
            continue;
        }
        let Some(refname) = worktree.branch.filter(|branch| refs.contains(branch)) else {
            continue;
        };
        let record = git.git_dir(&worktree.path).map_err(|error| error.to_string()).and_then(|git_dir| {
            read_folder_record(&System, &git_dir).map_err(|error| {
                format!("the folder record of {} cannot be read: {error}", worktree.path.display())
            })
        });
        match record {
            Ok(Some(record)) => found.push(FolderOnRef { path: worktree.path, refname, record }),
            Ok(None) => {}
            Err(_) if !worktree.path.exists() => {}
            Err(reason) => return Err(reason),
        }
    }
    Ok(found)
}
