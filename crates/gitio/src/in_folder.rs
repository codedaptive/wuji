//! in_folder: run a ccvcslib call in a folder the caller names, refusing a folder that is not there and naming the
//! folder in a failed git's error (SPEC-gitio, 'A failed git names the folder it ran in').
//! It reads the filesystem, so it has no unit tests; the ZIT tests/typed/folder_named_in_error.rs covers it, and
//! git_error_in_folder_tests.rs covers the naming.

use crate::git_error_in_folder::git_error_in_folder;
use crate::GitError;
use std::path::Path;

/// Refuses `folder` when it is not an existing directory (no args, no code, stderr `no folder at <folder>`) before
/// `run` asks ccvcslib: without the check git's start there fails as Unavailable, which reads as "git could not be
/// run". Otherwise `run`'s answer, its error passed through git_error_in_folder.
pub(crate) fn in_folder<T, E: Into<GitError>>(
    folder: &Path,
    run: impl FnOnce() -> Result<T, E>,
) -> Result<T, GitError> {
    if !folder.is_dir() {
        return Err(GitError::refusal(Vec::new(), format!("no folder at {}", folder.to_string_lossy())));
    }
    run().map_err(|error| git_error_in_folder(folder, error))
}
