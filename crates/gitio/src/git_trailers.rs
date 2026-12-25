//! Git::trailers: a message's trailers. It asks ccvcslib's question 48 (`message_trailers`) and returns its answer
//! unchanged.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

impl Git {
    /// The trailers of `message` as (key, value) in order, folded values unfolded, by git's trailer rules, except that
    /// a `---` line does not end the message. Read with no repository and no configuration file, so no trailer.*
    /// setting changes the answer.
    pub fn trailers(&self, message: &str) -> Result<Vec<(String, String)>, GitError> {
        GitVcs::default().message_trailers(&self.repo, message).map_err(git_error_from_vcs_error)
    }
}
