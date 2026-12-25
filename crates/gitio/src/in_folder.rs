use crate::git_error_in_folder::git_error_in_folder;
use crate::into_git_error::IntoGitError;
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn in_folder<T, E: IntoGitError>(
    folder: &Path,
    run: impl FnOnce() -> Result<T, E>,
) -> Result<T, GitError> {
    if !folder.is_dir() {
        return Err(GitError::refusal(Vec::new(), format!("no folder at {}", folder.to_string_lossy())));
    }
    run().map_err(|error| git_error_in_folder(folder, error))
}
