use std::path::Path;

use wuji_types::GitError;

use super::ContextError;

pub fn repository_error(dir: &Path, error: GitError) -> ContextError {
    match error.code {
        Some(_) => ContextError::NotARepository { dir: dir.to_path_buf(), error },
        None => ContextError::Git(error),
    }
}
