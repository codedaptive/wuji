use crate::signing_failed_stderr::SIGNING_FAILED_STDERR;
use crate::{GitError, SigningFailed};

impl GitError {
    pub fn signing_failed(&self) -> Option<SigningFailed> {
        let output = match self.stderr.strip_prefix(SIGNING_FAILED_STDERR)? {
            "" => "",
            rest => rest.strip_prefix(": ")?,
        };
        Some(SigningFailed { output: output.to_string() })
    }
}
