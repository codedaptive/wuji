use crate::{covered::covered, object::Object, store::Store, walk_folder::walk_folder};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{GitError, StatusPaths};

impl Store {
    pub(crate) fn status_paths(
        &self, files: &dyn FileSystem, folder: &Path,
    ) -> Result<StatusPaths, GitError> {
        let state = self.folder(folder)?;
        let mut head = self.head(folder)?.1.map(|id| self.files(&id)).transpose()?.unwrap_or_default();
        let index = state.index.as_ref().map(|id| self.files(id)).transpose()?.unwrap_or_default();
        let mut work = walk_folder(files, folder, &self.nested_folders(folder))?;
        let mut changed = Vec::new();
        for (path, id) in index {
            let local = work.remove(&path);
            if head.remove(&path).as_ref() != Some(&id)
                || covered(state.sparse.as_deref(), &path)
                    && !matches!(self.object(&id)?, Object::Blob(bytes) if local.as_ref() == Some(bytes))
            {
                changed.push(path);
            }
        }
        changed.extend(head.into_keys().filter(|path| !work.contains_key(path)));
        changed.sort();
        Ok(StatusPaths {
            changed: changed.into_iter().map(Into::into).collect(),
            untracked: work.into_keys().map(Into::into).collect(),
            conflicted: vec![],
        })
    }
}
