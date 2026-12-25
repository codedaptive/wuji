//! Git::with_trailers: a message with trailers added. It asks ccvcslib's question 60 (`message_with_trailers`) and
//! returns its answer unchanged.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use wuji_types::GitError;

impl Git {
    /// `message` with `trailers` added in order under git's default trailer rules (by default a trailer equal to its
    /// neighbour is not added), except that a `---` line does not end the message. Run with no repository and no
    /// configuration file, so no trailer.* setting changes the answer. A message holding a NUL, a key that is empty,
    /// starts with '-' or holds ':', '=', a line break or a NUL, and a value holding a line break or a NUL are errors
    /// with no code before git runs.
    pub fn with_trailers(&self, message: &str, trailers: &[(String, String)]) -> Result<String, GitError> {
        GitVcs::default().message_with_trailers(&self.repo, message, trailers).map_err(git_error_from_vcs_error)
    }
}
