//! GitError::is_killed_by_signal: the typed check for a git that a signal stopped.

use crate::GitError;

impl GitError {
    /// True exactly when the error has no exit code, its args are non-empty, and its stderr ends with
    /// `git <args joined by one space> was stopped by signal <n>` (`<n>` one or more ASCII digits), either as the whole
    /// stderr or after `<message>; `. That tail is the one ccvcslib's VcsFailure Display writes for a git killed by a
    /// signal (SPEC-gitio, 'A git that failed, or was killed'). It reads only GitError's fields and runs no git.
    /// On Windows no signal is set and a killed git has an exit code, so it answers false there.
    pub fn is_killed_by_signal(&self) -> bool {
        let Some((head, signal)) = self.stderr.rsplit_once(" was stopped by signal ") else {
            return false;
        };
        let run = format!("git {}", self.args.join(" "));
        self.code.is_none()
            && !self.args.is_empty()
            && !signal.is_empty()
            && signal.bytes().all(|byte| byte.is_ascii_digit())
            && (head == run || head.ends_with(&format!("; {run}")))
    }
}
