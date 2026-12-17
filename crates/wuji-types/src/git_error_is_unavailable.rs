use crate::unavailable_reason_prefix::UNAVAILABLE_REASON_PREFIX;
use crate::unavailable_stderr::UNAVAILABLE_STDERR;
use crate::GitError;

impl GitError {
    pub fn is_unavailable(&self) -> bool {
        self.args.is_empty()
            && self.code.is_none()
            && (self.stderr == UNAVAILABLE_STDERR || self.stderr.starts_with(UNAVAILABLE_REASON_PREFIX))
    }
}
