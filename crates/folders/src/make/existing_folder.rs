use std::path::Path;

use gitio::{git_path, realpath_forgiving, Git};

use super::{read_folder_record, FolderError};
use crate::record::FolderRecord;

pub fn existing_folder(git: &Git, path: &Path) -> Result<Option<FolderRecord>, FolderError> {
    let wanted = realpath_forgiving(path);
    let listed = git
        .worktree_list()
        .map_err(FolderError::Git)?
        .iter()
        .any(|w| realpath_forgiving(&w.path) == wanted);
    if listed {
        let git_dir = git.git_dir(&git_path(path)).map_err(FolderError::Git)?;
        return match read_folder_record(&git_dir)? {
            Some(record) => Ok(Some(record)),
            None => Err(not_a_folder(path, "a worktree with no Wuji folder record")),
        };
    }
    if !path.exists() {
        return Ok(None);
    }
    if path.is_dir() {
        let mut entries = std::fs::read_dir(path).map_err(|source| FolderError::Io {
            path: path.to_path_buf(),
            source,
        })?;
        if entries.next().is_none() {
            return Ok(None);
        }
    }
    Err(not_a_folder(path, "exists and is not a worktree"))
}

fn not_a_folder(path: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder {
        path: path.to_path_buf(),
        reason: reason.to_string(),
    }
}
