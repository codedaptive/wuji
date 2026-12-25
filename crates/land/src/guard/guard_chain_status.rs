use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{GuardChainState, GuardError, HookState};

use super::chain_hooks::chain_hooks;
use super::read_guard_chain::read_guard_chain;
use super::read_hook::read_hook;

pub fn guard_chain_status<G: ?Sized + GitRepo + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
) -> Result<GuardChainState, GuardError> {
    let chain = read_guard_chain(git, fs)?;
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let mut unrun = Vec::new();
    for name in chain_hooks(git, fs, chain.as_deref())? {
        if read_hook(fs, &hooks_dir, name)?.1 != HookState::Wuji {
            unrun.push(name.to_string());
        }
    }
    Ok(GuardChainState { chain, unrun })
}
