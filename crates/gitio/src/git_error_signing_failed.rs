//! GitError::signing_failed: the typed check for a commit git could not sign.

use crate::signing_failed_stderr::SIGNING_FAILED_STDERR;
use crate::{GitError, SigningFailed};

impl GitError {
    /// Some when stderr is `could not sign the commit` (output empty) or starts with `could not sign the commit: `
    /// (output the rest), as signing_failure_error writes it; None for any other text. It reads stderr only and runs
    /// no git, so the caller never matches the text itself.
    pub fn signing_failed(&self) -> Option<SigningFailed> {
        let output = match self.stderr.strip_prefix(SIGNING_FAILED_STDERR)? {
            "" => "",
            rest => rest.strip_prefix(": ")?,
        };
        Some(SigningFailed { output: output.to_string() })
    }
}
