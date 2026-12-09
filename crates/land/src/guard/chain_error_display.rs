//! How a chain refusal reads: git's failure, or the chain that is the hooks folder and why it cannot be.
//! chain_error_display_tests.

use std::fmt;

use super::ChainError;

impl fmt::Display for ChainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChainError::Git(e) => write!(f, "git could not read the hooks folder or the worktree top: {e}"),
            ChainError::HooksDir { chain, hooks_dir } => write!(
                f,
                "the chain \"{}\" is the hooks folder {} itself: Wuji's hooks there would run themselves",
                chain.display(),
                hooks_dir.display()
            ),
        }
    }
}
