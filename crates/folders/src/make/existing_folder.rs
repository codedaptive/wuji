use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{FolderError, FolderRecord, FsEntryKind, git_path};

use super::{not_a_folder, read_folder_record};

pub fn existing_folder<G: GitRepo + GitFolder + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    path: &Path,
) -> Result<Option<FolderRecord>, FolderError> {
    let kind = match fs.entry(path) {
        Ok(entry) => entry.map(|e| e.kind),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(source) => return Err(FolderError::Io { path: path.to_path_buf(), source }),
    };
    if kind == Some(FsEntryKind::Link) {
        return Err(not_a_folder(path, "a link is at this path"));
    }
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
    if kind.is_none() {
        return Ok(None);
    }
    if kind == Some(FsEntryKind::Folder) {
        let names = fs.list(path).map_err(|source| FolderError::Io { path: path.to_path_buf(), source })?;
        if names.as_ref().is_none_or(Vec::is_empty) {
            return Ok(None);
        }
    }
    Err(not_a_folder(path, "exists and is not a worktree"))
}
