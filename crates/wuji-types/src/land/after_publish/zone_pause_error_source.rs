use crate::ZonePauseError;

impl std::error::Error for ZonePauseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ZonePauseError::Git(e) => Some(e),
            ZonePauseError::Write(e) => Some(e),
            ZonePauseError::Unencodable { .. } => None,
        }
    }
}
