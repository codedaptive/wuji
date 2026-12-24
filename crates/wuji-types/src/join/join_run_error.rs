use crate::{GitError, JoinError, MarkedFile, Oid, OpRecord, OplogError};
use std::path::PathBuf;

#[derive(Debug)]
pub enum JoinRunError {
    Replay(JoinError),
    Oplog(OplogError),
    Git(GitError),
    ZoneMissing(String),
    RequestMissing(String),
    Unrelated { zone_ref: String, request_ref: String },
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
    StatePath(PathBuf),
    StateWrite { path: PathBuf, source: std::io::Error },
    NothingToResolve { state: PathBuf },
    StillMarked(Vec<MarkedFile>),
    StateStale { request_ref: String, expected: Oid, actual: Option<Oid>, state: PathBuf },
    StateRead { path: PathBuf, source: std::io::Error },
    StateCorrupt { path: PathBuf, reason: String },
    StateRemove { path: PathBuf, source: std::io::Error },
    FileRead { path: PathBuf, source: std::io::Error },
    ConflictedPathIsFolder { path: PathBuf },
    ConflictedPathRefused { path: Option<PathBuf>, reason: String },
    NotAResolveOp { op_id: String },
    RecordedStateCorrupt { op_id: String, reason: String },
    RestoreStale { request_ref: String, expected: Oid, actual: Option<Oid> },
    StatePresent { state: PathBuf },
}
