//! decide_hooks_path_setting: whether core.hooksPath, with the scope of the file that sets it, can be guarded by one
//! install in this repository alone. Pure; decide_hooks_path_setting_tests checks it.

use std::path::PathBuf;

use gitio::{ConfigScope, HooksPathSetting};

use super::decide_hooks_path::decide_hooks_path;
use super::hooks_path_verdict::HooksPathVerdict;

/// Unset passes. The form check (decide_hooks_path) runs first, so a relative or empty value is Relative whatever
/// its scope. A value that passes it is Shared when set in the system or global config, whose folder every
/// repository using that config shares, and passes when set in `local` or `worktree`.
pub(crate) fn decide_hooks_path_setting(setting: Option<HooksPathSetting>) -> HooksPathVerdict {
    let Some(setting) = setting else {
        return HooksPathVerdict::Passes;
    };
    if decide_hooks_path(Some(&setting.value)).is_err() {
        return HooksPathVerdict::Relative(PathBuf::from(setting.value));
    }
    // No catch-all arm: a scope gitio adds later must be decided here before the crate builds.
    match setting.scope {
        ConfigScope::System | ConfigScope::Global => HooksPathVerdict::Shared(setting),
        ConfigScope::Local | ConfigScope::Worktree => HooksPathVerdict::Passes,
    }
}
