use crate::GitMemory;
use std::path::{Path, PathBuf};
use wuji_api::GitRepo;
use wuji_types::{BaselineQuery, GitError, HooksPathSetting, Version};

impl GitRepo for GitMemory {
    fn repo(&self) -> &Path {
        &self.folder
    }

    fn at(&self, folder: &Path) -> Self {
        Self { folder: folder.to_owned(), ..self.clone() }
    }

    fn common_dir(&self) -> Result<PathBuf, GitError> {
        drop(self.begin("common_dir")?);
        Ok(self.top.join(".git"))
    }

    fn git_dir(&self, _: &Path) -> Result<PathBuf, GitError> {
        drop(self.begin("git_dir")?);
        Ok(self.top.join(".git"))
    }

    fn toplevel(&self) -> Result<PathBuf, GitError> {
        drop(self.begin("toplevel")?);
        Ok(self.top.clone())
    }

    fn hooks_path(&self) -> Result<PathBuf, GitError> {
        drop(self.begin("hooks_path")?);
        Ok(self.top.join(".git").join("hooks"))
    }

    fn hooks_path_setting(&self) -> Result<Option<HooksPathSetting>, GitError> {
        drop(self.begin("hooks_path_setting")?);
        Ok(None)
    }

    fn version(&self) -> Result<Version, GitError> {
        drop(self.begin("version")?);
        Ok(Version::FLOOR)
    }

    fn output_chars(&self, _: &Path, _: &BaselineQuery) -> Result<u64, GitError> {
        drop(self.begin("output_chars")?);
        Err(GitError::refusal(vec![], "git-memory holds no git output text"))
    }
}
