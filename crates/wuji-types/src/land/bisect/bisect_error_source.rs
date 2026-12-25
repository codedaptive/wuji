use super::BisectError;

impl std::error::Error for BisectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            BisectError::OriginMissing { .. }
            | BisectError::NotOnOrigin { .. }
            | BisectError::OffTheLine { .. }
            | BisectError::ProbeCouldNotRun { .. } => None,
            BisectError::Git(e) => Some(e),
            BisectError::Culprit(e) => Some(e),
        }
    }
}
