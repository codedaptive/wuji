use crate::{store::Store, GitMemory};
use wuji_types::GitError;

impl Store {
    pub(crate) fn remote(&self, name: &str, missing_code: i32) -> Result<GitMemory, GitError> {
        if name.is_empty() || name.starts_with('-') || name.contains('\0') {
            return Err(GitError::refusal(vec![], "invalid remote name"));
        }
        self.remotes.get(name).cloned().ok_or_else(|| GitError {
            args: vec![name.into()],
            code: Some(missing_code),
            stderr: format!("unknown remote: {name}"),
        })
    }
}
