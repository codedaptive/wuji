//! What of a request's attempts remains, read from the repository as remove_set_aside reads it. No unit test: it runs git
//! to list the refs and the worktrees; attempts_remaining_tests covers what counts; tests/folders/attempts_left.rs
//! covers it in a throwaway repository.

use wuji_api::{GitFolder, GitRefs};

use crate::make::FolderError;

pub fn attempts_left<G: GitRefs + GitFolder + ?Sized>(git: &G, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    Ok(super::attempts_remaining(zone, request, &refs, &worktrees))
}
