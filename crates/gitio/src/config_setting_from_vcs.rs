use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use ccvcslib::VcsError;
use wuji_types::{ConfigScope, ConfigSetting, GitError};

pub(crate) fn config_setting_from_vcs(
    answer: Result<Option<ccvcslib::ConfigSetting>, VcsError>,
) -> Result<Option<ConfigSetting>, GitError> {
    Ok(answer.map_err(git_error_from_vcs_error)?.map(|setting| ConfigSetting {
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
