use crate::Git;
use wuji_types::{ConfigSetting, GitError};

impl Git {
    pub fn hooks_path_setting(&self) -> Result<Option<ConfigSetting>, GitError> {
        self.config_setting("core.hooksPath")
    }
}
