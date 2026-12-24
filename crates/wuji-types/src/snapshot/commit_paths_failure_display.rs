use crate::{hooked_refusal_text, CommitPathsFailure};
use std::fmt;

impl fmt::Display for CommitPathsFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CommitPathsFailure::Paths(error) => write!(f, "{error}"),
            CommitPathsFailure::HookRefused(refusal) => {
                write!(f, "{}; no commit was written", hooked_refusal_text(refusal))
            }
        }
    }
}
