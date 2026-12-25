use crate::GitMemory;
use std::path::{Path, PathBuf};
use wuji_api::GitRepo;
use wuji_types::{BaselineQuery, ConfigSetting, GitError, Version};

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

    fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError> {
        self.begin("git_dir")?.git_dir(&self.top, &self.folder.join(folder), || self.files("git_dir"))
    }

    fn toplevel(&self) -> Result<PathBuf, GitError> {
        if self.begin("toplevel")?.bare && self.folder == self.top {
            return Err(GitError {
                args: ["rev-parse", "--show-toplevel"].map(String::from).into(),
                code: Some(128),
                stderr: "fatal: this operation must be run in a work tree".into(),
            });
        }
        Ok(self.top.clone())
    }

    fn hooks_path(&self) -> Result<PathBuf, GitError> {
        drop(self.begin("hooks_path")?);
        Ok(self.top.join(".git").join("hooks"))
    }

    fn hooks_path_setting(&self) -> Result<Option<ConfigSetting>, GitError> {
        drop(self.begin("hooks_path_setting")?);
        Ok(None)
    }

    fn config_setting(&self, _: &str) -> Result<Option<ConfigSetting>, GitError> {
        drop(self.begin("config_setting")?);
        Ok(None)
    }

    fn version(&self) -> Result<Version, GitError> {
        Ok(self.begin("version")?.version)
    }

    fn output_chars(&self, _: &Path, _: &BaselineQuery) -> Result<u64, GitError> {
        drop(self.begin("output_chars")?);
        Err(GitError::refusal(vec![], "git-memory holds no git output text"))
    }
}
