use crate::{store::Store, valid_path::valid_path, write_file::write_file};
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{path_text, GitError, Oid};

impl Store {
    pub(crate) fn write_blob_paths(
        &mut self, files: &dyn FileSystem, folder: &Path, tree: &Oid, paths: &[PathBuf],
    ) -> Result<(), GitError> {
        let state = self.folder(folder)?;
        if paths.is_empty() {
            return Ok(());
        }
        let source = self.files(tree)?;
        let mut index = state.index.as_ref().map(|id| self.files(id)).transpose()?.unwrap_or_default();
        let mut writes = Vec::new();
        for path in paths {
            let name = path_text(path)?;
            let id = source.get(&name).filter(|_| valid_path(&name))
                .ok_or_else(|| GitError::refusal(vec![], format!("not in tree: {name}")))?;
            writes.push((folder.join(&name), id));
            index.insert(name, id.clone());
        }
        let next = self.tree_of_files(&index.into_iter().collect::<Vec<_>>())?;
        for (path, id) in writes {
            write_file(files, &path, self.blob_bytes(id)?)?;
        }
        self.folder_mut(folder)?.index = Some(next);
        Ok(())
    }
}
