use crate::guard::GuardError;
use std::path::PathBuf;
use wuji_types::{GitError, JoinError, JoinRunError, MarkedFile, Oid, OpRecord, OplogError, TreeWithPathsAnswerError};

#[derive(Debug)]
pub enum ZoneResolveError {
    Git(GitError),
    Join(JoinError),
    Oplog(OplogError),
    Op(OpRecord),
    StillMarked { files: Vec<MarkedFile> },
    StateStale { state: PathBuf, refname: String, expected: Option<Oid>, actual: Option<Oid> },
    NothingToResolve { state: PathBuf },
    NotOurs { path: PathBuf, reason: String },
    Write(GuardError),
    Files(JoinRunError),
    Tree(TreeWithPathsAnswerError),
    Unencodable { path: PathBuf },
}
