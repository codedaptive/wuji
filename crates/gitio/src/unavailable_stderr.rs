//! UNAVAILABLE_STDERR and UNAVAILABLE_REASON_PREFIX: the stderr of gitio's could-not-be-run refusal, bare and with
//! its reason. Declarations only; git_error_is_unavailable_tests, git_error_unavailable_reason_tests and
//! git_error_from_vcs_error_tests exercise them.

/// The stderr GitError::from gives ccvcslib's VcsError::Unavailable and VcsError::Stopped; is_unavailable compares
/// against it, so both read this one constant.
pub(crate) const UNAVAILABLE_STDERR: &str = "git could not be run";

/// What GitError::from puts before ccvcslib's message for a git that was found but would not start (a Failed with
/// os_error set); is_unavailable and unavailable_reason look for it, so all three read this one constant.
pub(crate) const UNAVAILABLE_REASON_PREFIX: &str = "git could not be run: ";
