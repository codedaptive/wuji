use crate::{ChangeId, GitError, LandingStateError, Oid, OpRecord, OplogError, SquashError};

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
