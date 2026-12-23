use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{git_path, FsEntryKind};

use super::{not_a_folder, read_folder_record, FolderError};
use crate::record::FolderRecord;

pub fn existing_folder<G: GitRepo + GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
) -> Result<Option<FolderRecord>, FolderError> {
    let wanted = fs.realpath_forgiving(path);
    let listed = git
        .worktree_list()
        .map_err(FolderError::Git)?
        .iter()
        .any(|w| fs.realpath_forgiving(&w.path) == wanted);
    if listed {
        let git_dir = git.git_dir(&git_path(path)).map_err(FolderError::Git)?;
        return match read_folder_record(fs, &git_dir)? {
            Some(record) => Ok(Some(record)),
            None => Err(not_a_folder(path, "a worktree with no Wuji folder record")),
        };
    }
    let io = |source| FolderError::Io { path: path.to_path_buf(), source };
    let Ok(Some(entry)) = fs.entry(path) else {
        return Ok(None);
    };
    if matches!(entry.kind, FsEntryKind::Folder | FsEntryKind::Link) {
        match fs.list(path) {
            Ok(names) if names.as_ref().is_none_or(Vec::is_empty) => return Ok(None),
            Err(e) if entry.kind == FsEntryKind::Link && e.kind() == std::io::ErrorKind::NotADirectory => {}
            Err(e) => return Err(io(e)),
            Ok(_) => {}
        }
    }
    Err(not_a_folder(path, "exists and is not a worktree"))
}
