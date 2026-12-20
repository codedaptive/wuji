use super::PromoteError;
use std::error::Error;

impl Error for PromoteError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Git(e) => Some(e),
            Self::Oplog(e) => Some(e),
            _ => None,
        }
    }
}
