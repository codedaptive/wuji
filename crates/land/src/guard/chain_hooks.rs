use wuji_api::{FileSystem, GitRepo};

use super::list_chain_hooks::list_chain_hooks;
use super::resolve_chain::resolve_chain;
use super::GuardError;

pub(crate) fn chain_hooks<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    chain: Option<&str>,
) -> Result<Vec<&'static str>, GuardError> {
    let Some(chain) = chain else {
        return Ok(Vec::new());
    };
    list_chain_hooks(fs, &resolve_chain(chain, &git.toplevel().map_err(GuardError::Git)?))
}
