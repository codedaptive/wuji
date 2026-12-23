use std::path::Path;

use wuji_api::FileSystem;
use wuji_types::Worktree;

pub(crate) fn listed_worktree(fs: &dyn FileSystem, worktrees: &[Worktree], folder: &Path) -> Option<Worktree> {
    let listed = || worktrees.iter().filter(|w| !w.bare);
    if let Some(exact) = listed().find(|w| w.path == folder) {
        return Some(exact.clone());
    }
    let wanted = fs.realpath_forgiving(folder);
    listed().find(|w| fs.realpath_forgiving(&w.path) == wanted).cloned()
}
