//! resolve_chain: where a chain folder is, as core.hooksPath would be read. Pure; resolve_chain_tests.

use std::path::{Path, PathBuf};

/// An absolute `chain` as it is; a relative one under `top`, the top of the worktree the command or hook runs in, or
/// the git dir when there is no worktree (a bare store).
pub(crate) fn resolve_chain(chain: &str, top: &Path) -> PathBuf {
    let path = Path::new(chain);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        top.join(path)
    }
}
