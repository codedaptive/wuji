use super::WujiTrailerError;

impl std::error::Error for WujiTrailerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WujiTrailerError::Git(e) => Some(e),
            WujiTrailerError::ChangeId(e) => Some(e),
        }
    }
}
