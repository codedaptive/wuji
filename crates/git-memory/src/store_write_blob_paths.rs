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
        let source = self.entries(tree)?;
        let mut index = state.index.as_ref().map(|id| self.entries(id)).transpose()?.unwrap_or_default();
        let mut writes = Vec::new();
        for path in paths {
            let name = path_text(path)?;
            let entry = source.get(&name).filter(|_| valid_path(&name))
                .ok_or_else(|| GitError::refusal(vec![], format!("not in tree: {name}")))?;
            writes.push((folder.join(&name), entry));
            index.insert(name, entry.clone());
        }
        let next = self.tree_of_entries(&index.into_iter().collect::<Vec<_>>())?;
        for (path, (kind, id)) in writes {
            write_file(files, &path, *kind, self.blob_bytes(id)?)?;
        }
        self.folder_mut(folder)?.index = Some(next);
        Ok(())
    }
}
