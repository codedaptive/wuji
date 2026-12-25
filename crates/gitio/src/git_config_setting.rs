use crate::config_setting_from_vcs::config_setting_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{ConfigSetting, GitError};

pub(crate) fn git_config_setting(git: &Git, key: &str) -> Result<Option<ConfigSetting>, GitError> {
    config_setting_from_vcs(GitVcs::default().config_origin(&git.repo, key))
}
