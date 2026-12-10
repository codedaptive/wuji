//! ZonePauseError as a std error: its source is the wrapped git or guard error.

use crate::after_publish::ZonePauseError;

impl std::error::Error for ZonePauseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ZonePauseError::Git(e) => Some(e),
            ZonePauseError::Write(e) => Some(e),
            ZonePauseError::Unencodable { .. } => None,
        }
    }
}
