use crate::Git;
use wuji_api::GitRepo;
use std::path::{Path, PathBuf};
use wuji_types::{BaselineQuery, ConfigSetting, GitError, HooksPathSetting, Version};

impl GitRepo for Git {
    fn repo(&self) -> &Path {
        &self.repo
    }

    fn at(&self, folder: &Path) -> Self {
        Git::new(folder)
    }

    fn common_dir(&self) -> Result<PathBuf, GitError> {
        Git::common_dir(self)
    }

    fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError> {
        Git::git_dir(self, folder)
    }

    fn toplevel(&self) -> Result<PathBuf, GitError> {
        Git::toplevel(self)
    }

    fn hooks_path(&self) -> Result<PathBuf, GitError> {
        Git::hooks_path(self)
    }

    fn hooks_path_setting(&self) -> Result<Option<HooksPathSetting>, GitError> {
        Git::hooks_path_setting(self)
    }

    fn config_setting(&self, key: &str) -> Result<Option<ConfigSetting>, GitError> {
        Git::config_setting(self, key)
    }

    fn version(&self) -> Result<Version, GitError> {
        Git::version(self)
    }

    fn output_chars(&self, folder: &Path, query: &BaselineQuery) -> Result<u64, GitError> {
        Git::output_chars(self, folder, query)
    }
}
