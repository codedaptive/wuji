use crate::{check_paths::check_paths, folder_head_pair::folder_head_pair, store::Store};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_add(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        check_paths(paths)?;
        let Some(mut combined) = self.folder(folder)?.sparse.clone() else {
            return Err(GitError {
                args: ["sparse-checkout", "add", "--"].map(String::from).into_iter()
                    .chain(paths.iter().cloned()).collect(),
                code: Some(128),
                stderr: "fatal: no sparse-checkout to add to".into(),
            });
        };
        combined.extend_from_slice(paths);
        if let Err(error) = self.sparse_set(files, folder, &combined) {
            let state = self.folder(folder)?;
            if state.index.is_some() || folder_head_pair(&state.head, &self.refs) != (None, None) {
                return Err(error);
            }
        }
        Ok(())
    }
}
