//! GitError::is_unavailable: the typed check for a git that could not be run.

use crate::unavailable_stderr::{UNAVAILABLE_REASON_PREFIX, UNAVAILABLE_STDERR};
use crate::GitError;

impl GitError {
    /// True for the GitError that From<VcsError> makes from VcsError::Unavailable (git could not be run),
    /// VcsError::Stopped (stopped before it answered), or a Failed with os_error set (git found but would not start):
    /// no args, no code, and stderr exactly UNAVAILABLE_STDERR or starting with UNAVAILABLE_REASON_PREFIX. False for
    /// any error with args or an exit code, and for any other refusal text, the bare text with a trailing newline
    /// included. It answers without the caller matching stderr text.
    pub fn is_unavailable(&self) -> bool {
        self.args.is_empty()
            && self.code.is_none()
            && (self.stderr == UNAVAILABLE_STDERR || self.stderr.starts_with(UNAVAILABLE_REASON_PREFIX))
    }
}
