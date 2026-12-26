use ccvcslib::VcsError;
use wuji_types::{GitError, NOT_A_REPOSITORY_STDERR, UNAVAILABLE_REASON_PREFIX, UNAVAILABLE_STDERR};

pub(crate) fn git_error_from_vcs_error(error: VcsError) -> GitError {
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
            stderr: NOT_A_REPOSITORY_STDERR.to_string(),
        },
        VcsError::Unavailable | VcsError::Stopped { .. } => GitError::refusal(Vec::new(), UNAVAILABLE_STDERR),
    }
}
