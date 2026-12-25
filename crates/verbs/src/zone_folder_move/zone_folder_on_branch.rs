use std::path::PathBuf;

use wuji_types::Worktree;

pub fn zone_folder_on_branch(worktrees: &[Worktree], zone: &str) -> Option<PathBuf> {
    let branch = format!("refs/heads/zone/{zone}");
    worktrees
        .iter()
        .find(|worktree| !worktree.bare && !worktree.prunable && worktree.branch.as_deref() == Some(branch.as_str()))
        .map(|worktree| worktree.path.clone())
}
