//! chain_hooks: the hooks of Wuji's a chain needs beside its two. It runs git and reads a folder, so it has no unit
//! test; tests/guard_zit/chain.rs runs it through guard_install_chained and guard_chain_status.

use gitio::Git;

use super::list_chain_hooks::list_chain_hooks;
use super::resolve_chain::resolve_chain;
use super::GuardError;

/// No chain: none, and git is not asked. Else list_chain_hooks of the chain resolved against this worktree's top.
pub(crate) fn chain_hooks(git: &Git, chain: Option<&str>) -> Result<Vec<&'static str>, GuardError> {
    let Some(chain) = chain else {
        return Ok(Vec::new());
    };
    list_chain_hooks(&resolve_chain(chain, &git.toplevel().map_err(GuardError::Git)?))
}
