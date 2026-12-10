//! decide_chained_hook: which chain file, if any, a hook of Wuji's runs. Pure; decide_chained_hook_tests.

use std::path::{Path, PathBuf};

use super::git_hook_names::GIT_HOOK_NAMES;
use super::resolve_chain::resolve_chain;
use super::GuardVerdict;

/// The chain's `name` file to run, resolved against `top` (the hook's worktree top, or the git dir in a bare store),
/// when there is a chain, the verdict is not a refusal,
/// `name` is a git hook's (so no path leaves the chain folder) and `runnable` says git would run it. `verdict` is
/// None for a hook that is not one of the guard's two (run at once), Some(Allow) after the guard allowed.
pub fn decide_chained_hook(
    name: &str,
    verdict: Option<&GuardVerdict>,
    chain: Option<&str>,
    top: &Path,
    runnable: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let chain = chain?;
    if matches!(verdict, Some(GuardVerdict::Refuse { .. })) || !GIT_HOOK_NAMES.contains(&name) {
        return None;
    }
    let path = resolve_chain(chain, top).join(name);
    runnable(&path).then_some(path)
}
