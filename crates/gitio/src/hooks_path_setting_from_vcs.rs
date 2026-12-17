use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::{ConfigScope, GitError, HooksPathSetting};
use ccvcslib::{ConfigSetting, VcsError};

pub(crate) fn hooks_path_setting_from_vcs(
    answer: Result<Option<ConfigSetting>, VcsError>,
) -> Result<Option<HooksPathSetting>, GitError> {
    Ok(answer.map_err(git_error_from_vcs_error)?.map(|setting| HooksPathSetting {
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
