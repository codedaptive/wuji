use crate::{in_cone::in_cone, io_refusal::io_refusal, store::Store, write_file::write_file};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{FsEntryKind, GitError};

impl Store {
    pub(crate) fn sparse_off(&mut self, files: &dyn FileSystem, folder: &Path) -> Result<(), GitError> {
        let state = self.folder(folder)?;
        let (sparse, index) = (state.sparse.clone(), state.index.clone());
        match index {
            None => self.worktree_fill(files, folder)?,
            Some(tree) => {
                for (name, (kind, id)) in self.entries(&tree)? {
                    if in_cone(sparse.as_deref(), &name) {
                        continue;
                    }
                    let path = folder.join(&name);
                    if files.entry(&path).map_err(io_refusal(&path))?.is_some_and(|e| e.kind == FsEntryKind::Link) {
                        continue;
                    }
                    if files.read(&path).map_err(io_refusal(&path))?.is_none() {
                        write_file(files, &path, kind, self.blob_bytes(&id)?)?;
                    }
                }
            }
        }
        self.folder_mut(folder)?.sparse = None;
        Ok(())
    }
}
