use crate::{HookedCommitSquashError, JoinError, LandingStateError, OpRecord};

#[derive(Debug)]
pub enum SquashRequestError {
    Squash(HookedCommitSquashError),
    State(LandingStateError),
    Join(JoinError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
