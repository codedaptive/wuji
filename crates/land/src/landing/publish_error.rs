use crate::landing::{LandError, LandingStateError};
use crate::squash::SquashError;
use crate::origin::HotfixRefusal;
use gitio::GitError;
use oplog::{OplogError, OpPhase};

#[derive(Debug)]
pub enum PublishError {
    Squash(SquashError),
    Land(LandError),
    Git(GitError),
    Oplog(OplogError),
    State(LandingStateError),
    PushRefused { refname: String, refusal: HotfixRefusal },
    RemoteMissing { remote: String, refname: String },
    PushIntent { op_id: String, phase: OpPhase },
}
