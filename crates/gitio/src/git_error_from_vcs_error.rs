//! From<VcsError> for GitError: a ccvcslib error as the GitError a converted operation returns.

use crate::unavailable_stderr::{UNAVAILABLE_REASON_PREFIX, UNAVAILABLE_STDERR};
use crate::GitError;
use ccvcslib::VcsError;

impl From<VcsError> for GitError {
    /// A Failed with os_error set (git found but would not start) has no args, no code and stderr
    /// UNAVAILABLE_REASON_PREFIX then ccvcslib's message, unchanged: the args it tried are dropped, so
    /// git_error_in_folder adds no `-C` (the message names the folder already), and is_unavailable is true for it.
    /// Any other Failed keeps the arguments git ran with as args, git's exit status as code, and its Display as
    /// stderr: the message, then the signal that ended git when one did. NotAWorkingCopy is code 128 with stderr
    /// "fatal: not a git repository" and no args here (git_error_in_folder gives it `-C`, `<folder>` for a call given
    /// a folder): ccvcslib gives it for git's exit 128 saying so, and for a working directory that is missing or not a
    /// folder (before it starts git), so the code does not show that git ran. Unavailable, and Stopped (a git stopped
    /// before it answered), have no args, no code and the fixed stderr UNAVAILABLE_STDERR, which
    /// GitError::is_unavailable checks for; Stopped's lock files are not carried.
    fn from(error: VcsError) -> GitError {
        match error {
            VcsError::Failed(failure) if failure.os_error.is_some() => {
                GitError::refusal(Vec::new(), format!("{UNAVAILABLE_REASON_PREFIX}{}", failure.message))
            }
            VcsError::Failed(failure) => {
                let stderr = failure.to_string();
                GitError { args: failure.args, code: failure.exit_status, stderr }
            }
            VcsError::NotAWorkingCopy => GitError {
                args: Vec::new(),
                code: Some(128),
                stderr: "fatal: not a git repository".to_string(),
            },
            VcsError::Unavailable | VcsError::Stopped { .. } => GitError::refusal(Vec::new(), UNAVAILABLE_STDERR),
        }
    }
}
