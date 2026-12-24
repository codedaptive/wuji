use crate::GitError;

const UNREACHABLE_ERRORS: [&str; 2] = ["Could not read from remote repository", "unable to access '"];

impl GitError {
    pub fn is_unreachable(&self) -> bool {
        self.code == Some(128)
            && UNREACHABLE_ERRORS.into_iter().any(|phrase| self.stderr.contains(phrase))
    }
}
