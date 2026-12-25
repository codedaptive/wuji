use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::GuardError;

use super::chain_dir::chain_dir;
use super::list_chain_hooks::list_chain_hooks;

pub(crate) fn chain_hooks<G: ?Sized + GitRepo + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
    chain: Option<&str>,
) -> Result<Vec<&'static str>, GuardError> {
    let Some(chain) = chain else {
        return Ok(Vec::new());
    };
    list_chain_hooks(fs, &chain_dir(git, fs, chain).map_err(GuardError::Git)?)
}
