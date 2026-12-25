use std::fmt;

use crate::RecoverStopped;

impl fmt::Display for RecoverStopped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.error)
    }
}
