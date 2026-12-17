use crate::{Git, GitError, HooksPathSetting};

impl Git {
    pub fn hooks_path_setting(&self) -> Result<Option<HooksPathSetting>, GitError> {
        self.config_setting("core.hooksPath")
    }
}
