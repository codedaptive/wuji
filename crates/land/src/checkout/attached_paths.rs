use std::path::PathBuf;
use wuji_types::Worktree;

pub fn attached_paths(list: &[Worktree], branch: &str) -> Vec<PathBuf> {
    let refname = format!("refs/heads/{branch}");
    list.iter()
        .filter(|entry| !entry.bare && !entry.prunable && entry.branch.as_ref() == Some(&refname))
        .map(|entry| entry.path.clone())
        .collect()
}
