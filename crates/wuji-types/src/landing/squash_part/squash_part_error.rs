use crate::{HookedCommitSquashError, JoinError, LandingStateError, OpRecord};

#[derive(Debug)]
pub enum SquashPartError {
    Squash(HookedCommitSquashError),
    State(LandingStateError),
    Join(JoinError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
