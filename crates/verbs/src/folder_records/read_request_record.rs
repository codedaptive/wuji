use wuji_api::{FoldersOps, GitFolder};
use wuji_types::{FolderKind, FolderRecord};

pub fn read_request_record<G, F>(git: &G, folders: &F, zone: &str, request: &str) -> Result<Option<FolderRecord>, String>
where
    G: GitFolder + ?Sized,
    F: FoldersOps + ?Sized,
{
    let worktrees = git.worktree_list().map_err(|_| "git could not list the repository's worktrees".to_string())?;
    for worktree in worktrees.into_iter().filter(|worktree| !worktree.bare) {
        let Some(admin_dir) = &worktree.admin_dir else {
            continue;
        };
        let record = folders
            .read_folder_record(admin_dir)
            .map_err(|_| format!("the folder record of {} cannot be read", worktree.path.display()))?;
        if let Some(record) = record.filter(|record| {
            record.kind == FolderKind::Request && record.zone == zone && record.request.as_deref() == Some(request)
        }) {
            return Ok(Some(record));
        }
    }
    Ok(None)
}
