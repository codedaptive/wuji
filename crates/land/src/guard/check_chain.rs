use std::path::PathBuf;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::ChainError;

use super::chain_dir::chain_dir;

pub fn check_chain<G: ?Sized + GitRepo + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
    chain: &str,
) -> Result<(), ChainError> {
    let resolved = chain_dir(git, fs, chain).map_err(ChainError::Git)?;
    let hooks_dir = git.hooks_path().map_err(ChainError::Git)?;
    if fs.realpath_forgiving(&resolved) == fs.realpath_forgiving(&hooks_dir) {
        return Err(ChainError::HooksDir { chain: PathBuf::from(chain), hooks_dir });
    }
    Ok(())
}
