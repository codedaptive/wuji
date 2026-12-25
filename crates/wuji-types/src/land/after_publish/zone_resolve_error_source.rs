use crate::ZoneResolveError;

impl std::error::Error for ZoneResolveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ZoneResolveError::Git(e) => Some(e),
            ZoneResolveError::Join(e) => Some(e),
            ZoneResolveError::Oplog(e) => Some(e),
            ZoneResolveError::Write(e) => Some(e),
            ZoneResolveError::Tree(e) => Some(e),
            ZoneResolveError::Op(_)
            | ZoneResolveError::StillMarked { .. }
            | ZoneResolveError::StateStale { .. }
            | ZoneResolveError::NothingToResolve { .. }
            | ZoneResolveError::NotOurs { .. }
            | ZoneResolveError::Files(_)
            | ZoneResolveError::Unencodable { .. } => None,
        }
    }
}
