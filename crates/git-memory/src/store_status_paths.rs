use crate::same_mode::same_mode;
use crate::{covered::covered, in_cone::in_cone, object::Object, store::Store, walk_folder::walk_folder};
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::{GitError, StatusPaths};

impl Store {
    pub(crate) fn status_paths(
        &self, files: &dyn FileSystem, folder: &Path,
    ) -> Result<StatusPaths, GitError> {
        let state = self.folder(folder)?;
        let mut head = self.head(
            folder,
            &["-c", "diff.autoRefreshIndex=false", "status", "--porcelain=v2", "-z",
                "--untracked-files=all", "--no-renames"],
            "fatal: bad object HEAD",
        )?.1.map(|id| self.entries(&id)).transpose()?.unwrap_or_default();
        let index = state.index.as_ref().map(|id| self.entries(id)).transpose()?.unwrap_or_default();
        let mut work = walk_folder(files, folder, &self.nested_folders(folder), &[])?;
        let mut changed = Vec::new();
        for (path, entry) in index {
            let local = work.remove(&path);
            if head.remove(&path).as_ref() != Some(&entry)
                || (local.is_some() || in_cone(state.sparse.as_deref(), &path))
                    && !matches!(self.object(&entry.1)?, Object::Blob(blob) if local.as_ref()
                        .is_some_and(|(walked, bytes)| bytes == blob && same_mode(*walked, entry.0, true)))
            {
                changed.push(path);
            }
        }
        changed.extend(head.into_keys());
        let resolved = |path: &String| state.unmerged.binary_search(path).is_err();
        changed.retain(resolved);
        changed.sort();
        Ok(StatusPaths {
            changed: changed.into_iter().map(Into::into).collect(),
            untracked: work.into_keys().filter(resolved)
                .filter(|path| !covered(Some(&state.ignored), path)).map(Into::into).collect(),
            conflicted: state.unmerged.iter().map(Into::into).collect(),
        })
    }
}
