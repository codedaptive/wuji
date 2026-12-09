//! git_error_from_join: a join refusal as a GitError, so land's errors carry settle_receipts' refusals through their
//! Git arms. git_error_from_join_tests covers it.

use gitio::GitError;
use join::JoinError;

/// `JoinError::Git(e)` is `e`. Any other refusal is a GitError with no arguments and no exit code whose stderr is
/// the refusal's text: land's error enums have no join arm, and cli matches them as they are.
pub(crate) fn git_error_from_join(error: JoinError) -> GitError {
    match error {
        JoinError::Git(error) => error,
        other => GitError { args: Vec::new(), code: None, stderr: other.to_string() },
    }
}
