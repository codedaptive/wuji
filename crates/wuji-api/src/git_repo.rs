use std::path::{Path, PathBuf};
use wuji_types::{BaselineQuery, ConfigSetting, GitError, HooksPathSetting, Version};

pub trait GitRepo {
    fn repo(&self) -> &Path;
    fn at(&self, folder: &Path) -> Self where Self: Sized;
    fn common_dir(&self) -> Result<PathBuf, GitError>;
    fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError>;
    fn toplevel(&self) -> Result<PathBuf, GitError>;
    fn hooks_path(&self) -> Result<PathBuf, GitError>;
    fn hooks_path_setting(&self) -> Result<Option<HooksPathSetting>, GitError>;
    fn config_setting(&self, key: &str) -> Result<Option<ConfigSetting>, GitError>;
    fn version(&self) -> Result<Version, GitError>;
    fn output_chars(&self, folder: &Path, query: &BaselineQuery) -> Result<u64, GitError>;
}
