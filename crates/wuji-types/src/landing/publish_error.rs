use crate::{GitError, HotfixRefusal, LandError, LandingStateError, OpPhase, OplogError, SquashError};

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
