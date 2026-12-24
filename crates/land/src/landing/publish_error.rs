use crate::landing::{LandError, LandingStateError};
use crate::origin::HotfixRefusal;
use crate::squash::SquashError;
use wuji_types::{GitError, OpPhase, OplogError};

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
