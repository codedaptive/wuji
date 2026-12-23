use crate::{check_paths::check_paths, folder_head_pair::folder_head_pair, in_cone::in_cone,
    io_refusal::io_refusal, store::Store, write_file::write_file};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::GitError;

impl Store {
    pub(crate) fn sparse_set(
        &mut self, files: &dyn FileSystem, folder: &Path, paths: &[String],
    ) -> Result<(), GitError> {
        check_paths(paths)?;
        let mut sorted = paths.to_vec();
        sorted.sort();
        sorted.dedup();
        self.folder_mut(folder)?.sparse = Some(sorted);
        let state = self.folder(folder)?;
        let tree = match (folder_head_pair(&state.head, &self.refs), &state.index) {
            ((Some(_), None), _) => return Ok(()),
            (_, Some(index)) => index.clone(),
            ((None, None), None) => return Err(GitError {
                args: ["read-tree", "-m", "-u", "HEAD"].map(String::from).into(),
                code: Some(128),
                stderr: "fatal: failed to unpack tree object HEAD".into(),
            }),
            ((_, Some(commit)), None) => {
                let tree = self.commit_info(&commit)?.tree.clone();
                self.folder_mut(folder)?.index = Some(tree.clone());
                tree
            }
        };
        for (name, id) in self.files(&tree)? {
            let path = folder.join(&name);
            let local = files.read(&path).map_err(io_refusal(&path))?;
            match (in_cone(Some(paths), &name), local) {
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
