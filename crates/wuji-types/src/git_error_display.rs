use crate::GitError;
use std::fmt;

impl fmt::Display for GitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.args.is_empty() {
            f.write_str("git: ")?;
        } else {
            write!(f, "git {}: ", self.args.join(" "))?;
        }
        match self.code {
            Some(code) => write!(f, "exit code {code}")?,
            None => f.write_str("no exit code")?,
        }
        write!(f, ": {}", self.stderr.trim_end())
    }
}
