//! guard_chain_status: the guard's chain and the chain files no hook of Wuji's runs, read without writing. It runs
//! git and reads files, so it has no unit test; tests/guard_zit/chain.rs compares its whole GuardChainState after a
//! chained install, after a chain file is added, and with no chain.

use gitio::Git;

use super::chain_hooks::chain_hooks;
use super::read_guard_chain::read_guard_chain;
use super::read_hook::read_hook;
use super::{GuardChainState, GuardError, HookState};

/// guard.json's chain, and each name chain_hooks gives for it, in that order, whose hook in the folder git runs hooks
/// from (core.hooksPath honoured) is not Wuji's: missing, or someone else's. No chain: nothing is unrun.
pub fn guard_chain_status(git: &Git) -> Result<GuardChainState, GuardError> {
    let chain = read_guard_chain(git)?;
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let mut unrun = Vec::new();
    for name in chain_hooks(git, chain.as_deref())? {
        if read_hook(&hooks_dir, name)?.1 != HookState::Wuji {
            unrun.push(name.to_string());
        }
    }
    Ok(GuardChainState { chain, unrun })
}
