//! SigningFailed: a commit git could not sign, as GitError::signing_failed reads it.

/// The signer's failure: `output` is the signer's stderr as git gives it, empty when it wrote none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningFailed {
    pub output: String,
}
