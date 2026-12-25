use crate::{GitError, HotfixRefusal, LandError, LandingStateError, OpPhase, OplogError, SquashError};
use std::path::PathBuf;

#[derive(Debug)]
pub enum PublishError {
    Squash(SquashError),
    Land(LandError),
    Git(GitError),
    Oplog(OplogError),
    State(LandingStateError),
    PushRefused { refname: String, refusal: HotfixRefusal },
    CheckedOut { branch: String, paths: Vec<PathBuf> },
    RemoteMissing { remote: String, refname: String },
    PushIntent { op_id: String, phase: OpPhase },
}
