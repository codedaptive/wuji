use crate::CommitPathsError;
use wuji_api::FileSystem;
use wuji_types::FsEntryKind;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn symlinked_ancestor(fs: &dyn FileSystem, folder: &Path, path: &Path) -> Result<(), CommitPathsError> {
    let parts: Vec<_> = path.components().collect();
    let mut link = PathBuf::new();
    for part in &parts[..parts.len().saturating_sub(1)] {
        link.push(part);
        match fs.entry(&folder.join(&link)) {
            Ok(Some(meta)) if meta.kind == FsEntryKind::Link => {
                return Err(CommitPathsError::ThroughSymlink { path: path.to_path_buf(), link });
            }
            Ok(None) => return Ok(()),
            Ok(Some(_)) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(CommitPathsError::Ancestor { path: path.to_path_buf(), error }),
        }
    }
    Ok(())
}
