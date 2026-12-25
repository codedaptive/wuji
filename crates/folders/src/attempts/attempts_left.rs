use wuji_api::{GitFolder, GitRefs};

use wuji_types::FolderError;

pub fn attempts_left<G: GitRefs + GitFolder + ?Sized>(git: &G, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    Ok(super::attempts_remaining(zone, request, &refs, &worktrees))
}
