use crate::GitError;

impl GitError {
    pub fn refusal(args: Vec<String>, message: impl Into<String>) -> GitError {
        GitError {
            args,
            code: None,
            stderr: message.into(),
        }
    }
}
