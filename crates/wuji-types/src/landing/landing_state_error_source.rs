use crate::LandingStateError;

impl std::error::Error for LandingStateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LandingStateError::Git { source, .. } => Some(source),
            LandingStateError::Read { source, .. }
            | LandingStateError::Write { source, .. }
            | LandingStateError::Remove { source, .. } => Some(source),
            LandingStateError::Corrupt { .. } => None,
        }
    }
}
