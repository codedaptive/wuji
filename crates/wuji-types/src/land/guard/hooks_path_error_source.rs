use super::HooksPathError;

impl std::error::Error for HooksPathError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            HooksPathError::Git(e) => Some(e),
            HooksPathError::Relative { .. } | HooksPathError::Shared { .. } => None,
        }
    }
}
