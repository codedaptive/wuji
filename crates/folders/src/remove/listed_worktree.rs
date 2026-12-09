//! listed_worktree: the worktree git lists at a folder's path, whether or not the folder is still there.
//! No unit test: it reads the filesystem. tests/folders/removal.rs covers it through remove_set_aside, present and gone.

use std::path::Path;

use gitio::{realpath_forgiving, Worktree};

/// The non-bare entry of `worktrees` at `folder`: one whose path is `folder` exactly, else one whose path and
/// `folder` agree once each is resolved by gitio's realpath_forgiving (its longest existing prefix canonicalized).
/// The second match is needed because a macOS temp path reaches git through /private, and a gone folder cannot be
/// canonicalized whole. None: git lists no worktree there.
pub(crate) fn listed_worktree(worktrees: &[Worktree], folder: &Path) -> Option<Worktree> {
    let listed = || worktrees.iter().filter(|w| !w.bare);
    if let Some(exact) = listed().find(|w| w.path == folder) {
        return Some(exact.clone());
    }
    let wanted = realpath_forgiving(folder);
    listed().find(|w| realpath_forgiving(&w.path) == wanted).cloned()
}
