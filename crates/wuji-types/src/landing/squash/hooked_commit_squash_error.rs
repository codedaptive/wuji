use crate::{HookedCommitRefusal, SquashError};

#[derive(Debug)]
pub enum HookedCommitSquashError {
    Squash(SquashError),
    Refused(HookedCommitRefusal),
    Unreadable { part: String, message: String },
}
