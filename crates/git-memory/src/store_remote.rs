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
            stderr: match missing_code {
                128 => format!(
                    "fatal: '{name}' does not appear to be a git repository\n\
                     fatal: Could not read from remote repository.\n\n\
                     Please make sure you have the correct access rights\n\
                     and the repository exists."
                ),
                _ => format!("error: No such remote '{name}'"),
            },
        })
    }
}
