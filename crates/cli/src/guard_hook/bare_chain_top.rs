//! bare_chain_top: where a relative chain resolves when the hook runs with no worktree. Pure;
//! bare_chain_top_tests covers it.

use std::path::{Path, PathBuf};

use wuji_types::Worktree;

/// `common` when the first entry of `worktrees` (git lists the main one first) is bare: a bare store resolves a
/// relative chain against its git dir. None otherwise, an empty list included.
pub(crate) fn bare_chain_top(worktrees: &[Worktree], common: &Path) -> Option<PathBuf> {
    worktrees.first().filter(|main| main.bare).map(|_| common.to_path_buf())
}
