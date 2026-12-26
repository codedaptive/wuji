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
        Ok(self.begin("common_dir")?.common_dir(&self.top))
    }

    fn git_dir(&self, folder: &Path) -> Result<PathBuf, GitError> {
        let store = self.begin("git_dir")?;
        let key = self.folder_key(&store, &self.folder.join(folder));
        store.git_dir(&self.top, &key, self.files("git_dir"))
    }

    fn toplevel(&self) -> Result<PathBuf, GitError> {
        let store = self.begin("toplevel")?;
        store.toplevel(&self.top, &self.folder_key(&store, &self.folder))
    }

    fn hooks_path(&self) -> Result<PathBuf, GitError> {
        Ok(self.begin("hooks_path")?.common_dir(&self.top).join("hooks"))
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
