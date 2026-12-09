//! ChainError as a std error: its source is the inner GitError; a HooksDir refusal has none.
//! chain_error_source_tests.

use super::ChainError;

impl std::error::Error for ChainError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ChainError::Git(e) => Some(e),
            ChainError::HooksDir { .. } => None,
        }
    }
}
