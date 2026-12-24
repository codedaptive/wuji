use crate::GitError;

const PUSH_FAILURE_PREFIX: &str = "error: failed to push some refs to ";

impl GitError {
    pub fn is_pre_push_refusal(&self) -> bool {
        self.code == Some(1)
            && self.stderr.trim_end().lines().last().is_some_and(|line| line.starts_with(PUSH_FAILURE_PREFIX))
    }
}
