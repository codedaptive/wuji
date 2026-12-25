use crate::into_git_error::IntoGitError;
use std::path::Path;
use wuji_types::GitError;

pub(crate) fn git_error_in_folder(folder: &Path, error: impl IntoGitError) -> GitError {
    let mut error = error.into_git_error();
    if error.args.is_empty() && error.code.is_none() {
        return error;
    }
    error.args.splice(0..0, ["-C".to_string(), folder.to_string_lossy().into_owned()]);
    error
}
