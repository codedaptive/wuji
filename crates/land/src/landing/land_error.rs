use crate::landing::LandingStateError;
use crate::squash::SquashError;
use wuji_types::{GitError, Oid, OpRecord, OplogError, WujiTrailerError};

#[derive(Debug)]
pub enum LandError {
    Squash(SquashError),
    Git(GitError),
    Oplog(OplogError),
    Trailers(WujiTrailerError),
    State(LandingStateError),
    NoZone { commit: Oid },
    NoLandingState { origin: Oid, integration: Oid },
    IntegrationElsewhere { expected: Oid, actual: Oid },
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
}
