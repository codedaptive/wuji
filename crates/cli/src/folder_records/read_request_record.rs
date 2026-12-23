use wuji_system::System;
use folders::make::read_folder_record;
use folders::{FolderKind, FolderRecord};
use gitio::Git;

pub(crate) fn read_request_record(git: &Git, zone: &str, request: &str) -> Result<Option<FolderRecord>, String> {
    let worktrees = git.worktree_list().map_err(|_| "git could not list the repository's worktrees".to_string())?;
    for worktree in worktrees.into_iter().filter(|worktree| !worktree.bare) {
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        let record = read_folder_record(&System, admin_dir)
            .map_err(|_| format!("the folder record of {} cannot be read", worktree.path.display()))?;
        if let Some(record) = record.filter(|record| {
            record.kind == FolderKind::Request && record.zone == zone && record.request.as_deref() == Some(request)
        }) {
            return Ok(Some(record));
        }
    }
    Ok(None)
}
