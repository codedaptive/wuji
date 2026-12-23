use crate::{in_cone::in_cone, io_refusal::io_refusal, store::Store, valid_path::valid_path, write_file::write_file};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_set(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        if let Some(path) = paths.iter().find(|path| !valid_path(path)) {
            return Err(GitError::refusal(vec![], format!("invalid path: {path}")));
        }
        let mut sorted = paths.to_vec();
        sorted.sort();
        sorted.dedup();
        self.folder_mut(folder)?.sparse = Some(sorted);
        let Some(commit) = self.head(folder)?.1 else { return Ok(()) };
        let tree = match &self.folder(folder)?.index {
            Some(index) => index.clone(),
            None => {
                let tree = self.commit_info(&commit)?.tree.clone();
                self.folder_mut(folder)?.index = Some(tree.clone());
                tree
            }
        };
        for (name, id) in self.files(&tree)? {
            let path = folder.join(&name);
            let local = files.read(&path).map_err(io_refusal(&path))?;
            match (in_cone(paths, &name), local) {
                (true, None) => write_file(files, &path, self.blob_bytes(&id)?)?,
                (false, Some(bytes)) if bytes == self.blob_bytes(&id)? => {
                    remove_clean(files, folder, &path)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

fn remove_clean(files: &dyn FileSystem, folder: &Path, path: &Path) -> Result<(), GitError> {
    files.remove_file(path).map_err(io_refusal(path))?;
    for dir in path.ancestors().skip(1) {
        if dir == folder || !files.list(dir).map_err(io_refusal(dir))?.is_some_and(|names| names.is_empty()) {
            break;
        }
        files.remove_tree(dir).map_err(io_refusal(dir))?;
    }
    Ok(())
}
