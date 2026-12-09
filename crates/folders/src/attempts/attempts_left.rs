//! What of a request's attempts remains, read from the repository as remove_set_aside reads it. No unit test: it runs git
//! to list the refs and the worktrees; attempts_remaining_tests covers what counts; tests/folders/attempts_left.rs
//! covers it in a throwaway repository.

use gitio::Git;

use crate::make::FolderError;

/// What of `request`'s attempts in `zone` remains: each try branch `refs/heads/try/<zone>/<request>/<k>` with a
/// canonical k, by full name, then each orphan attempt folder, by path as display text (attempts_remaining). Empty
/// when nothing remains. Moves nothing and takes no lock. A git error listing refs or worktrees is Git.
pub fn attempts_left(git: &Git, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
    let refs = git
        .list_refs(&format!("refs/heads/try/{zone}/{request}/"))
        .map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    Ok(super::attempts_remaining(zone, request, &refs, &worktrees))
}
