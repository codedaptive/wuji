use crate::into_git_error::IntoGitError;
use std::path::Path;
use wuji_types::{GitError, NOT_A_REPOSITORY_STDERR};

pub(crate) fn git_error_in_folder(
    folder: &Path,
    error: impl IntoGitError,
    stands: impl FnOnce(&Path) -> bool,
) -> GitError {
    let mut error = error.into_git_error();
    let not_a_working_copy =
        error.args.is_empty() && error.code == Some(128) && error.stderr == NOT_A_REPOSITORY_STDERR;
    if (not_a_working_copy || error.unavailable_reason().is_some()) && !stands(folder) {
        return GitError::no_folder(folder);
    }
    if error.args.is_empty() && error.code.is_none() {
        return error;
    }
    error.args.splice(0..0, ["-C".to_string(), folder.to_string_lossy().into_owned()]);
    error
}
