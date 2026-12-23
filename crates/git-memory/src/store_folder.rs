use crate::{folder_state::FolderState, store::Store};
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn folder(&self, folder: &Path) -> Result<&FolderState, GitError> {
        self.folders.get(folder).ok_or_else(|| {
            GitError::refusal(vec![], format!("not a worktree: {}", folder.display()))
        })
    }
}
