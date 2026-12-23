use crate::store::Store;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn worktree_remove(
        &mut self, files: &dyn FileSystem, top: &Path, path: &Path, force: bool,
    ) -> Result<(), GitError> {
        let refused = |why: &str| GitError {
            args: vec![], code: Some(128), stderr: format!("{} {why}", path.display()),
        };
        if path == top {
            return Err(refused("is a main working tree"));
        }
        self.folder(path)?;
        if !force {
            let status = self.status_paths(files, path)?;
            if !status.changed.is_empty() || !status.untracked.is_empty() {
                return Err(refused("contains modified or untracked files, use --force to delete it"));
            }
        }
        files.remove_tree(path)
            .map_err(|error| GitError::refusal(vec![], format!("{}: {error}", path.display())))?;
        self.folders.remove(path);
        Ok(())
    }
}
