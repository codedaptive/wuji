use super::ChangeIdError;

impl std::error::Error for ChangeIdError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ChangeIdError::Random { source } => Some(source),
            ChangeIdError::Malformed { .. } => None,
        }
    }
}
