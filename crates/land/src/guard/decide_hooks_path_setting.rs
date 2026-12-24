use std::path::PathBuf;

use wuji_types::{ConfigScope, HooksPathSetting};

use super::decide_hooks_path::decide_hooks_path;
use super::hooks_path_verdict::HooksPathVerdict;

pub(crate) fn decide_hooks_path_setting(setting: Option<HooksPathSetting>) -> HooksPathVerdict {
    let Some(setting) = setting else {
        return HooksPathVerdict::Passes;
    };
    if decide_hooks_path(Some(&setting.value)).is_err() {
        return HooksPathVerdict::Relative(PathBuf::from(setting.value));
    }
    match setting.scope {
        ConfigScope::System | ConfigScope::Global => HooksPathVerdict::Shared(setting),
        ConfigScope::Local | ConfigScope::Worktree => HooksPathVerdict::Passes,
    }
}
