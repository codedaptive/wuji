use crate::{ConfigScope, ConfigSetting, GitError};
use ccvcslib::{ConfigSetting as VcsConfigSetting, VcsError};

pub(crate) fn config_setting_from_vcs(
    answer: Result<Option<VcsConfigSetting>, VcsError>,
) -> Result<Option<ConfigSetting>, GitError> {
    Ok(answer?.map(|setting| ConfigSetting {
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
