use crate::unavailable_reason_prefix::UNAVAILABLE_REASON_PREFIX;
use crate::GitError;

impl GitError {
    pub fn unavailable_reason(&self) -> Option<&str> {
        if !self.is_unavailable() {
            return None;
        }
        self.stderr.strip_prefix(UNAVAILABLE_REASON_PREFIX)
    }
}
