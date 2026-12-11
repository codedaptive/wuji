use crate::landing::LandingStateError;
use crate::squash::HookedCommitSquashError;
use join::JoinError;
use oplog::OpRecord;

#[derive(Debug)]
pub enum SquashRequestError {
    Squash(HookedCommitSquashError),
    State(LandingStateError),
    Join(JoinError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
