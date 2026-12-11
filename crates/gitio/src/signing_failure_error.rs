//! signing_failure_error: ccvcslib's SigningFailed answer as a GitError.

use crate::signing_failed_stderr::SIGNING_FAILED_STDERR;
use crate::GitError;

/// A GitError with stderr `could not sign the commit`, then `: <output>` when the signer's output is not empty (kept
/// as is, not trimmed). Its args are empty and its code None: ccvcslib v0.7.3's SigningFailed carries no args or exit
/// code, so there are none to give.
pub(crate) fn signing_failure_error(output: &str) -> GitError {
    GitError {
        args: Vec::new(),
        code: None,
        stderr: match output {
            "" => SIGNING_FAILED_STDERR.to_string(),
            _ => format!("{SIGNING_FAILED_STDERR}: {output}"),
        },
    }
}
