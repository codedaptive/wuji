use super::attached_paths;
use std::path::PathBuf;
use wuji_api::GitFolder;
use wuji_types::GitError;

pub fn attached_checkouts<G: ?Sized + GitFolder>(git: &G, branch: &str) -> Result<Vec<PathBuf>, GitError> {
    Ok(attached_paths(&git.worktree_list()?, branch))
}
