//! zone_folder_on_branch: the folder git lists with a zone's branch checked out, found in a worktree list.

use std::path::PathBuf;

use wuji_types::Worktree;

/// The path of the first worktree in `worktrees`, in the order given, that is neither bare nor prunable and has
/// `refs/heads/zone/<zone>` checked out; None when there is none.
pub fn zone_folder_on_branch(worktrees: &[Worktree], zone: &str) -> Option<PathBuf> {
    let branch = format!("refs/heads/zone/{zone}");
    worktrees
        .iter()
        .find(|worktree| !worktree.bare && !worktree.prunable && worktree.branch.as_deref() == Some(branch.as_str()))
        .map(|worktree| worktree.path.clone())
}
