use crate::git_config_setting::git_config_setting;
use crate::Git;
use wuji_types::{ConfigSetting, GitError};

pub(crate) fn git_hooks_path_setting(git: &Git) -> Result<Option<ConfigSetting>, GitError> {
    git_config_setting(git, "core.hooksPath")
}
