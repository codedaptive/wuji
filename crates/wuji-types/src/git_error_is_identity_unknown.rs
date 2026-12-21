use crate::GitError;

const IDENTITY_ERRORS: [&str; 4] = [
    "Author identity unknown",
    "Committer identity unknown",
    "unable to auto-detect email address",
    "empty ident name",
];

impl GitError {
    pub fn is_identity_unknown(&self) -> bool {
        IDENTITY_ERRORS.into_iter().any(|phrase| self.stderr.contains(phrase))
    }
}
