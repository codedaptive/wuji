use crate::{check_paths::check_paths, head_unpack_refusal::head_unpack_refusal,
    sparse_normalize::sparse_normalize, store::Store};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_add(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        check_paths(paths)?;
        let refusal = |stderr: String| GitError {
            args: ["sparse-checkout", "add", "--"].map(String::from).into_iter()
                .chain(paths.iter().cloned()).collect(),
            code: Some(128),
            stderr,
        };
        let Some(listed) = self.folder(folder)?.sparse.clone() else {
            return Err(refusal("fatal: no sparse-checkout to add to".into()));
        };
        let tracked = self.tracked_files(folder)?;
        let cone = sparse_normalize(&listed, paths, &|path| tracked.contains(path)).map_err(refusal)?;
        match self.sparse_write(files, folder, cone) {
            Err(error) if error != head_unpack_refusal() => Err(error),
            _ => Ok(()),
        }
    }
}
