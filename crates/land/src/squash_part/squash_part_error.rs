use crate::landing::LandingStateError;
use crate::squash::HookedCommitSquashError;
use wuji_types::{JoinError, OpRecord};

#[derive(Debug)]
pub enum SquashPartError {
    Squash(HookedCommitSquashError),
    State(LandingStateError),
    Join(JoinError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
