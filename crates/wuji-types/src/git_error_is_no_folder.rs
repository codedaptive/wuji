use crate::GitError;
use std::path::Path;

impl GitError {
    pub fn is_no_folder(&self) -> Option<&Path> {
        if self.args.is_empty() && self.code.is_none() {
            self.stderr.strip_prefix("no folder at ").map(Path::new)
        } else {
            None
        }
    }
}
