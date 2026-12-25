use crate::RecoverStopped;

impl std::error::Error for RecoverStopped {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
