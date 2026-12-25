use crate::config_setting_from_vcs::config_setting_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::{ConfigSetting, GitError};

impl Git {
    pub fn config_setting(&self, key: &str) -> Result<Option<ConfigSetting>, GitError> {
        config_setting_from_vcs(GitVcs::default().config_origin(&self.repo, key))
    }
}
