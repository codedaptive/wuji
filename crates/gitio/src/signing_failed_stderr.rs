//! SIGNING_FAILED_STDERR: the stderr of gitio's signing failure. A declaration only; signing_failure_error_tests and
//! git_error_signing_failed_tests exercise it.

/// The stderr signing_failure_error starts with and GitError::signing_failed reads, so both use this one constant.
pub(crate) const SIGNING_FAILED_STDERR: &str = "could not sign the commit";
