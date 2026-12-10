//! Display for ZonePauseError: each variant says why and names what it carries; each says the pause was not written.

use crate::after_publish::ZonePauseError;
use std::fmt;

impl fmt::Display for ZonePauseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZonePauseError::Git(e) => write!(f, "zone pause git: {e}; the pause was not written"),
            ZonePauseError::Write(e) => write!(f, "zone pause write: {e}; the pause was not written"),
            ZonePauseError::Unencodable { path } => write!(
                f,
                "conflicted path {} is not UTF-8 and cannot be written without loss; the pause was not written",
                path.display()
            ),
        }
    }
}
