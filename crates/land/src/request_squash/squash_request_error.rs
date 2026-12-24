use crate::landing::LandingStateError;
use crate::squash::HookedCommitSquashError;
use wuji_types::{JoinError, OpRecord};

#[derive(Debug)]
pub enum SquashRequestError {
    Squash(HookedCommitSquashError),
    State(LandingStateError),
    Join(JoinError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
