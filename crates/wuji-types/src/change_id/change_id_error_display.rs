use std::fmt;

use super::ChangeIdError;

impl fmt::Display for ChangeIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChangeIdError::Malformed { text, reason } => write!(f, "not a change ID: {text:?}: {reason}"),
            ChangeIdError::Random { source } => {
                write!(f, "cannot draw 16 bytes from the system's random source for a new change ID: {source}")
            }
        }
    }
}
