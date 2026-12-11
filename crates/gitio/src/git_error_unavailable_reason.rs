//! GitError::unavailable_reason: why git could not be run, when gitio knows.

use crate::unavailable_stderr::UNAVAILABLE_REASON_PREFIX;
use crate::GitError;

impl GitError {
    /// The text after "git could not be run: " when is_unavailable is true and stderr carries that prefix (a git that
    /// was found but would not start; the text is ccvcslib's message, unchanged); None for the bare could-not-be-run
    /// error and for every other error. It reads only GitError's fields and runs no git.
    pub fn unavailable_reason(&self) -> Option<&str> {
        if !self.is_unavailable() {
            return None;
        }
        self.stderr.strip_prefix(UNAVAILABLE_REASON_PREFIX)
    }
}
