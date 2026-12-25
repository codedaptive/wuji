use crate::EvidenceError;
use std::fmt;

impl fmt::Display for EvidenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvidenceError::BadName { name } => write!(
                f,
                "{name:?} is not an evidence name (lowercase letters, digits and -, 1 to 40 characters); nothing was \
                 recorded"
            ),
            EvidenceError::BadDetail { detail } => {
                write!(f, "the detail {detail:?} holds a line break, but a detail is one line; nothing was recorded")
            }
            EvidenceError::Git(e) => write!(f, "evidence git: {e}"),
            EvidenceError::Oplog(e) => write!(f, "evidence op log: {e}"),
        }
    }
}
