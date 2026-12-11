//! GitError::is_killed_by_signal: the typed check for a git that a signal stopped.

use crate::GitError;

impl GitError {
    /// True exactly when the error has no exit code, and its stderr ends with `git <run> was stopped by signal <n>`
    /// (`<n>` one or more ASCII digits), either as the whole stderr or after `<message>; `, where `<run>` is its args
    /// joined by one space, or those args with a leading `-C`, `<folder>` pair left out; either must be non-empty.
    /// That tail is the one ccvcslib's VcsFailure Display writes for a git killed by a signal (SPEC-gitio, 'A git that
    /// failed, or was killed'); ccvcslib's args never name the folder, which a call given a folder adds to args alone
    /// (git_error_in_folder). It reads only GitError's fields and runs no git.
    /// On Windows no signal is set and a killed git has an exit code, so it answers false there.
    pub fn is_killed_by_signal(&self) -> bool {
        let Some((head, signal)) = self.stderr.rsplit_once(" was stopped by signal ") else {
            return false;
        };
        let ran = |args: &[String]| {
            let run = format!("git {}", args.join(" "));
            !args.is_empty() && (head == run || head.ends_with(&format!("; {run}")))
        };
        let ran_in_folder = match self.args.as_slice() {
            [flag, _folder, rest @ ..] => flag == "-C" && ran(rest),
            _ => false,
        };
        self.code.is_none()
            && !signal.is_empty()
            && signal.bytes().all(|byte| byte.is_ascii_digit())
            && (ran(&self.args) || ran_in_folder)
    }
}
