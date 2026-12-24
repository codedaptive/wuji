use crate::{folder_head_pair::folder_head_pair, store::Store};
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        let state = self.folder(folder)?;
        Ok(state.sparse.is_some()
            && !(state.index.is_none() && folder_head_pair(&state.head, &self.refs) == (None, None)))
    }
}
