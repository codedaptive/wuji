use std::path::{Path, PathBuf};

use wuji_api::FileSystem;
use wuji_types::Worktree;

pub fn branch_holder(fs: &dyn FileSystem, worktrees: &[Worktree], branch_ref: &str, path: &Path) -> Option<PathBuf> {
    let wanted = fs.realpath_forgiving(path);
    worktrees
        .iter()
        .find(|w| w.branch.as_deref() == Some(branch_ref) && fs.realpath_forgiving(&w.path) != wanted)
        .map(|w| w.path.clone())
}
