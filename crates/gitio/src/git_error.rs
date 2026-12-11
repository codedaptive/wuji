//! GitError: gitio's one error type.

/// A git run that failed, or a refusal made before or without running git.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitError {
    /// The git arguments, converted lossily: a non-UTF-8 argument shows with U+FFFD. A call given a folder begins them
    /// with `-C`, `<folder>` when the error has args or a code (git_error_in_folder); a ccvcslib answer it could not
    /// read carries neither, so it names no folder.
    pub args: Vec<String>,
    /// The exit code; None when git was killed by a signal, did not start, or never ran.
    pub code: Option<i32>,
    /// What git wrote to stderr (lossy UTF-8), or ccvcslib's words when git said none (for example "not a revision
    /// id"), then (after `; ` when that text is not empty) `git <args> was stopped by signal <n>` when a signal ended
    /// git, the tail `is_killed_by_signal` reads; or the refusal's message.
    pub stderr: String,
}

impl std::error::Error for GitError {}
