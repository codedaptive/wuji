//! check_chain: refuse a chain folder that is the hooks folder itself.
//! It runs git, so it has no sibling unit test; tests/guard_zit/chain.rs runs it on throwaway repositories.

use std::fs;
use std::path::{Path, PathBuf};

use gitio::Git;

use super::resolve_chain::resolve_chain;
use super::ChainError;

/// Refuses a chain that resolves, against this worktree's top, to the hooks folder git uses: Wuji's hooks there
/// would run themselves. Callers run it before guard_install_chained. Writes nothing.
pub fn check_chain(git: &Git, chain: &str) -> Result<(), ChainError> {
    let resolved = resolve_chain(chain, &git.toplevel().map_err(ChainError::Git)?);
    let hooks_dir = git.hooks_path().map_err(ChainError::Git)?;
    if canonical(&resolved) == canonical(&hooks_dir) {
        return Err(ChainError::HooksDir { chain: PathBuf::from(chain), hooks_dir });
    }
    Ok(())
}

/// The canonical path, or the path as it is when it cannot be canonicalised (a folder not there yet).
fn canonical(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}
