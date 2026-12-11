//! git_error_in_folder: a failed git's GitError naming the folder it ran in (SPEC-gitio, 'A failed git names the
//! folder it ran in').

use crate::GitError;
use std::path::Path;

/// `error` as a GitError whose args begin `-C`, `<folder>` (lossy, as the other args are) when git ran: args not
/// empty, or args empty with an exit code (NotAWorkingCopy, which then has args exactly `-C`, `<folder>`). An error
/// with no args and no code is returned as it is, whether or not git ran: the could-not-be-run error (with or
/// without its reason), a refusal made before git runs, or an answer ccvcslib or gitio could not read after git ran
/// (for example "not cone mode"), which carries no args either. Code and stderr never
/// change: ccvcslib ran git with `folder` as its working directory, so its args never name it.
pub(crate) fn git_error_in_folder(folder: &Path, error: impl Into<GitError>) -> GitError {
    let mut error = error.into();
    if error.args.is_empty() && error.code.is_none() {
        return error;
    }
    error.args.splice(0..0, ["-C".to_string(), folder.to_string_lossy().into_owned()]);
    error
}
