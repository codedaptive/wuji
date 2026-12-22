use std::path::{Path, PathBuf};

use gitio::{realpath_forgiving, Worktree};

pub fn branch_holder(worktrees: &[Worktree], branch_ref: &str, path: &Path) -> Option<PathBuf> {
    let wanted = realpath_forgiving(path);
    worktrees
        .iter()
        .find(|w| w.branch.as_deref() == Some(branch_ref) && realpath_forgiving(&w.path) != wanted)
        .map(|w| w.path.clone())
}
