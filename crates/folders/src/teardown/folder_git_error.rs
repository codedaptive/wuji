//! folder_git_error: a git error that names the folder git ran in. ccvcslib runs a read such as status_paths in the
//! folder (its working directory) and records only the args it passed, so the error alone does not say where. An
//! error with no args (gitio's form for git unavailable or stopped, and for not a working copy) is kept as it is, so
//! GitError::is_unavailable still answers true for git unavailable or stopped.

use std::path::Path;

use gitio::GitError;

/// `error` with `-C <folder>` put in front of its args, the form `git -C <folder> <args>` that names where git ran,
/// unless an arg already is the folder's path. An error with no args comes back unchanged: is_unavailable needs its
/// args empty (and no code), so git unavailable or stopped stays recognisable; not a working copy then names no
/// folder. The code and stderr are kept as they are.
pub(crate) fn folder_git_error(folder: &Path, error: GitError) -> GitError {
    let folder = folder.to_string_lossy();
    if error.args.is_empty() || error.args.iter().any(|arg| *arg == folder) {
        return error;
    }
    GitError {
        args: [vec!["-C".to_string(), folder.into_owned()], error.args].concat(),
        ..error
    }
}
