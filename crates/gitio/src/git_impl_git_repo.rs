use crate::git_common_dir::git_common_dir;
use crate::git_config_setting::git_config_setting;
use crate::git_git_dir::git_git_dir;
use crate::git_hooks_path::git_hooks_path;
use crate::git_hooks_path_setting::git_hooks_path_setting;
use crate::git_output_chars::git_output_chars;
use crate::git_toplevel::git_toplevel;
use crate::git_version::git_version;
use crate::Git;
use wuji_api::GitRepo;
use std::path::{Path, PathBuf};
use wuji_types::{BaselineQuery, ConfigSetting, GitError, Version};

impl GitRepo for Git {
    fn repo(&self) -> &Path {
        &self.repo
    }

    fn at(&self, folder: &Path) -> Self {
        Git::new(folder)
    }

    fn common_dir(&self) -> Result<PathBuf, GitError> {
        git_common_dir(self)
    }

    fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError> {
        git_git_dir(self, folder)
    }

    fn toplevel(&self) -> Result<PathBuf, GitError> {
        git_toplevel(self)
    }

    fn hooks_path(&self) -> Result<PathBuf, GitError> {
        git_hooks_path(self)
    }

    fn hooks_path_setting(&self) -> Result<Option<ConfigSetting>, GitError> {
        git_hooks_path_setting(self)
    }

    fn config_setting(&self, key: &str) -> Result<Option<ConfigSetting>, GitError> {
        git_config_setting(self, key)
    }

    fn version(&self) -> Result<Version, GitError> {
        git_version(self)
    }

    fn output_chars(&self, folder: &Path, query: &BaselineQuery) -> Result<u64, GitError> {
        git_output_chars(self, folder, query)
    }
}
