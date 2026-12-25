use crate::RereviewError;

impl std::error::Error for RereviewError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            RereviewError::Git(e) => Some(e),
            RereviewError::Trailers(e) => Some(e),
            RereviewError::NotSameChange { .. } | RereviewError::NoParent { .. } => None,
        }
    }
}
