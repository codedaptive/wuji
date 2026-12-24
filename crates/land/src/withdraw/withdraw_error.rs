use crate::landing::LandingStateError;
use crate::squash::SquashError;
use wuji_types::{ChangeId, GitError, Oid, OpRecord, OplogError};

#[derive(Debug)]
pub enum WithdrawError {
    Squash(SquashError),
    Git(GitError),
    Oplog(OplogError),
    State(LandingStateError),
    Published { zone: String, commit: Oid, origin: Oid },
    Landing { zone: String, commit: Oid, change_id: ChangeId },
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
