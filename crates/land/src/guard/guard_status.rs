//! guard_status: whether the guard is installed, read without writing. It runs git and reads files, so it has no
//! unit test. tests/land_rit/guard_installation.rs compares its whole GuardState after installs, for an
//! untouched repo, and for a foreign pre-push; tests/guard_zit/shared_hooks.rs checks `shared` and `relative`.

use gitio::Git;

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::hooks_path_verdict::HooksPathVerdict;
use super::read_guard_config::read_guard_config;
use super::read_hooks::read_hooks;
use super::{GuardError, GuardState, SharedHooksPath};

/// guard.json's branches, the state of both hooks in the folder git runs hooks from (core.hooksPath honoured), and
/// what check_hooks_path's decision says of core.hooksPath: `shared` when it would refuse it as Shared, `relative`
/// when as Relative. It refuses nothing and writes nothing.
pub fn guard_status(git: &Git) -> Result<GuardState, GuardError> {
    let refs = read_guard_config(git)?;
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let [(_, reference_transaction), (_, pre_push)] = read_hooks(&hooks_dir)?;
    let (shared, relative) = match decide_hooks_path_setting(git.hooks_path_setting().map_err(GuardError::Git)?) {
        HooksPathVerdict::Passes => (None, None),
        HooksPathVerdict::Relative(value) => (None, Some(value)),
        HooksPathVerdict::Shared(setting) => (
            Some(SharedHooksPath {
                value: setting.value.into(),
                scope: setting.scope,
                origin: setting.origin,
                folder: hooks_dir.clone(),
            }),
            None,
        ),
    };
    Ok(GuardState { refs, hooks_dir, reference_transaction, pre_push, shared, relative })
}
