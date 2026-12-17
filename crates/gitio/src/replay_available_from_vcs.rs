use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::GitError;
use ccvcslib::VcsError;

pub(crate) fn replay_available_from_vcs(answer: Result<bool, VcsError>) -> Result<bool, GitError> {
    match answer {
        Err(VcsError::Failed(failure)) if failure.exit_status == Some(129) => Ok(false),
        answer => answer.map_err(git_error_from_vcs_error),
    }
}
