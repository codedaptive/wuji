use crate::{io_refusal::io_refusal, store::Store};
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{FsEntryKind, GitError};

impl Store {
    pub(crate) fn git_dir(
        &self, top: &Path, folder: &Path, files: Result<&(dyn FileSystem + Send + Sync), GitError>,
    ) -> Result<PathBuf, GitError> {
        let is_folder = |files: &(dyn FileSystem + Send + Sync), path: &Path| {
            let entry = files.entry(path).map_err(io_refusal(folder))?;
            Ok::<_, GitError>(entry.is_some_and(|facts| facts.kind == FsEntryKind::Folder))
        };
        if let Some(root) = self.folder_root(folder) {
            if let Some(files) = files.as_ref().ok().copied().filter(|_| root != folder) {
                if !is_folder(files, &files.realpath_forgiving(folder))? {
                    return Err(GitError::no_folder(folder));
                }
            }
            return Ok(self.admin_dir(top, root).unwrap_or_else(|| self.common_dir(top)));
        }
        if is_folder(files?, folder)? {
            return Err(GitError {
                args: vec!["-C".into(), folder.to_string_lossy().into_owned()],
                code: Some(128),
                stderr: "fatal: not a git repository".into(),
            });
        }
        Err(GitError::no_folder(folder))
    }
}
