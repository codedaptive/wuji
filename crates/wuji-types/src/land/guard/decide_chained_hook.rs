use std::path::{Path, PathBuf};

use super::git_hook_names::GIT_HOOK_NAMES;
use super::resolve_chain::resolve_chain;
use super::GuardVerdict;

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
