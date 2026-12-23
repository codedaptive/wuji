use crate::{io_refusal::io_refusal, store::Store};
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;
use wuji_types::{FsEntryKind, GitError};

impl Store {
    pub(crate) fn git_dir<'f>(
        &self, top: &Path, folder: &Path,
        files: impl FnOnce() -> Result<&'f (dyn FileSystem + Send + Sync), GitError>,
    ) -> Result<PathBuf, GitError> {
        if let Some(root) = self.folders.keys()
            .filter(|path| folder.starts_with(path))
            .max_by_key(|path| path.components().count())
        {
            return Ok(self.admin_dir(top, root).unwrap_or_else(|| top.join(".git")));
        }
        let entry = files()?.entry(folder).map_err(io_refusal(folder))?;
        if entry.is_some_and(|facts| facts.kind == FsEntryKind::Folder) {
            return Err(GitError {
                args: vec!["-C".into(), folder.to_string_lossy().into_owned()],
                code: Some(128),
                stderr: "fatal: not a git repository".into(),
            });
        }
        Err(GitError::refusal(vec![], format!("no folder at {}", folder.to_string_lossy())))
    }
}
