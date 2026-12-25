use crate::{in_cone::in_cone, store::Store};
use std::path::Path;
use wuji_types::GitError;

impl Store {
    pub(crate) fn is_sparse(&self, folder: &Path) -> Result<bool, GitError> {
        let state = self.folder(folder)?;
        let (Some(cone), Some(index)) = (&state.sparse, &state.index) else {
            return Ok(false);
        };
        Ok(self.files(index)?.keys().any(|name| !in_cone(Some(cone), name)))
    }
}
