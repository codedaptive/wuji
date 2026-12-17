use crate::config_setting_from_vcs::config_setting_from_vcs;
use crate::{ConfigSetting, Git, GitError};
use ccvcslib::{GitVcs, Vcs};

impl Git {
    pub fn config_setting(&self, key: &str) -> Result<Option<ConfigSetting>, GitError> {
        config_setting_from_vcs(GitVcs::default().config_origin(&self.repo, key))
    }
}
