use crate::TreeWithPathsAnswerError;
use std::fmt;

impl fmt::Display for TreeWithPathsAnswerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TreeWithPathsAnswerError::Refused(refusal) => fmt::Display::fmt(refusal, f),
            TreeWithPathsAnswerError::Unreadable { message } => write!(f, "git's answer could not be used: {message}"),
            TreeWithPathsAnswerError::Git(error) => fmt::Display::fmt(error, f),
        }
    }
}
