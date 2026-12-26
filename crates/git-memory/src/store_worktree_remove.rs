use crate::{io_refusal::io_refusal, store::Store};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn worktree_remove(
        &mut self, files: &dyn FileSystem, top: &Path, path: &Path, force: bool,
    ) -> Result<(), GitError> {
        let refused = |why: &str| GitError {
            args: vec![], code: Some(128), stderr: format!("fatal: '{}' {why}", path.display()),
        };
        if path == top {
            return Err(refused("is a main working tree"));
        }
        if !self.folders.contains_key(path) {
            return Err(refused("is not a working tree"));
        }
        let absent = files.entry(path).map_err(io_refusal(path))?.is_none();
        if !absent && !force {
            let status = self.status_paths(files, path)?;
            if !status.changed.is_empty() || !status.untracked.is_empty() {
                return Err(refused("contains modified or untracked files, use --force to delete it"));
            }
        }
        if !absent {
            files.remove_tree(path).map_err(io_refusal(path))?;
        }
        self.folders.remove(path);
        Ok(())
    }
}
