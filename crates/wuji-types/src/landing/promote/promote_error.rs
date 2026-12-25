use crate::{GitError, Oid, OpRecord, OplogError, PushRefusal};
use std::path::PathBuf;

#[derive(Debug)]
pub enum PromoteError {
    NotProtected { branch: String },
    NoCommit { commit: String },
    NotForward { found: Oid, to: Oid },
    RemoteDiverged { found: Oid, to: Oid },
    PushRefused { refname: String, refusal: PushRefusal },
    CheckedOut { branch: String, paths: Vec<PathBuf> },
    PushNotRecorded { op_id: String, pushed: bool },
    OpFailed(OpRecord),
    Oplog(OplogError),
    Git(GitError),
}
