//! hooks_path_setting_from_vcs: ccvcslib's answer to question 92 (`config_origin`) for core.hooksPath as
//! Git::hooks_path_setting's.

use crate::{ConfigScope, GitError, HooksPathSetting};
use ccvcslib::{ConfigSetting, VcsError};

/// The setting with its value and origin as ccvcslib gives them and its scope as gitio's; None stays None, and an
/// error is as GitError::from reads it.
pub(crate) fn hooks_path_setting_from_vcs(
    answer: Result<Option<ConfigSetting>, VcsError>,
) -> Result<Option<HooksPathSetting>, GitError> {
    Ok(answer?.map(|setting| HooksPathSetting {
        value: setting.value,
        scope: scope_from_vcs(setting.scope),
        origin: setting.origin,
    }))
}

fn scope_from_vcs(scope: ccvcslib::ConfigScope) -> ConfigScope {
    match scope {
        ccvcslib::ConfigScope::System => ConfigScope::System,
        ccvcslib::ConfigScope::Global => ConfigScope::Global,
        ccvcslib::ConfigScope::Local => ConfigScope::Local,
        ccvcslib::ConfigScope::Worktree => ConfigScope::Worktree,
    }
}
