use crate::GitMemory;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl GitMemory {
    pub(crate) fn files(&self, method: &str) -> Result<&(dyn FileSystem + Send + Sync), GitError> {
        self.files.as_ref().map(|files| files.0.as_ref()).ok_or_else(|| {
            GitError::refusal(vec![], format!("git-memory holds no files: {method} needs a FileSystem"))
        })
    }
}
