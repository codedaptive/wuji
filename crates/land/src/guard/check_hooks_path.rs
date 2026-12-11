//! check_hooks_path: read core.hooksPath and the scope of the file that sets it, through gitio, and refuse a value git
//! would resolve per worktree or one set in the system or global config. It writes nothing.
//! It only calls gitio, so it has no sibling unit test; its decision is decide_hooks_path_setting, with
//! decide_hooks_path_setting_tests. tests/guard_zit/shared_hooks.rs runs the Shared refusal in a child process with
//! its own global and system config; tests/land_rit/check_hooks_path.rs runs it on throwaway repositories with the
//! value in their own config: unset, absolute and `~/` values pass, relative and empty values are refused, a broken
//! config is a Git failure, and none of them writes anything.

use std::path::PathBuf;

use gitio::Git;

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::hooks_path_verdict::HooksPathVerdict;
use super::HooksPathError;

/// Refuses a core.hooksPath that git would resolve per worktree (Relative), and one that passes that check but is set
/// in the system or global config (Shared, naming the value, scope, file and the hooks folder git resolves it to),
/// since every repository using that config shares that folder. Callers must run it before guard_install_chained,
/// which would otherwise put hooks where git does not look from every worktree, or where other repositories run them.
/// A value gitio cannot read (a broken config, or a value that is not UTF-8) is a Git failure.
pub fn check_hooks_path(git: &Git) -> Result<(), HooksPathError> {
    match decide_hooks_path_setting(git.hooks_path_setting().map_err(HooksPathError::Git)?) {
        HooksPathVerdict::Passes => Ok(()),
        HooksPathVerdict::Relative(value) => Err(HooksPathError::Relative { value }),
        HooksPathVerdict::Shared(setting) => Err(HooksPathError::Shared {
            value: PathBuf::from(setting.value),
            scope: setting.scope,
            origin: setting.origin,
            folder: git.hooks_path().map_err(HooksPathError::Git)?,
        }),
    }
}
