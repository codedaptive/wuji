//! HooksPathVerdict: what decide_hooks_path_setting answers for core.hooksPath and its scope. A declaration only;
//! decide_hooks_path_setting_tests checks each verdict.

use std::path::PathBuf;

use gitio::HooksPathSetting;

/// Whether core.hooksPath lets one install guard every worktree of this repository and no other repository.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum HooksPathVerdict {
    /// Unset, or a value in a form that passes set in the repository's own config (`local` or `worktree`).
    Passes,
    /// A value git resolves per worktree (relative or empty), whatever its scope; the value as written.
    Relative(PathBuf),
    /// A value in a form that passes, set in the system or global config, so its folder is shared.
    Shared(HooksPathSetting),
}
