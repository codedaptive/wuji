//! chain_hook_names: which of a chain folder's files get a hook of Wuji's to run them. Pure; chain_hook_names_tests.

use super::git_hook_names::GIT_HOOK_NAMES;
use super::guard_hook_names::GUARD_HOOK_NAMES;

/// The git hook names, in githooks(5) order, that appear in `files`, without Wuji's two: those hooks run the chain's
/// pre-push and reference-transaction themselves. A file whose name is not a git hook's is ignored.
pub(crate) fn chain_hook_names(files: &[String]) -> Vec<&'static str> {
    GIT_HOOK_NAMES
        .into_iter()
        .filter(|name| !GUARD_HOOK_NAMES.contains(name) && files.iter().any(|file| file == name))
        .collect()
}
