use std::path::PathBuf;

use wuji_api::{FileSystem, GitRepo};

use super::resolve_chain::resolve_chain;
use super::ChainError;

pub fn check_chain<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem, chain: &str) -> Result<(), ChainError> {
    let resolved = resolve_chain(chain, &git.toplevel().map_err(ChainError::Git)?);
    let hooks_dir = git.hooks_path().map_err(ChainError::Git)?;
    if fs.realpath_forgiving(&resolved) == fs.realpath_forgiving(&hooks_dir) {
        return Err(ChainError::HooksDir { chain: PathBuf::from(chain), hooks_dir });
    }
    Ok(())
}
