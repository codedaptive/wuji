use wuji_api::{FileSystem, GitRepo};
use wuji_types::{GuardError, GuardState, SharedHooksPath};

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::hooks_path_verdict::HooksPathVerdict;
use super::read_guard_file::read_guard_file;
use super::read_hooks::read_hooks;

pub fn guard_status<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<GuardState, GuardError> {
    let (refs, protected) = match read_guard_file(git, fs)? {
        Some(file) => (Some(file.refs), file.protected),
        None => (None, Vec::new()),
    };
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let [(_, reference_transaction), (_, pre_push)] = read_hooks(fs, &hooks_dir)?;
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
    Ok(GuardState { refs, protected, hooks_dir, reference_transaction, pre_push, shared, relative })
}
