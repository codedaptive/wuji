use crate::squash::SquashError;
use wuji_types::HookedCommitRefusal;

#[derive(Debug)]
pub enum HookedCommitSquashError {
    Squash(SquashError),
    Refused(HookedCommitRefusal),
    Unreadable { part: String, message: String },
}
