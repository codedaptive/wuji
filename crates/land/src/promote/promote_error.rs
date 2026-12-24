use wuji_types::{GitError, Oid, OpRecord, OplogError, PushRefusal};

#[derive(Debug)]
pub enum PromoteError {
    NotProtected { branch: String },
    NoCommit { commit: String },
    NotForward { found: Oid, to: Oid },
    RemoteDiverged { found: Oid, to: Oid },
    PushRefused { refname: String, refusal: PushRefusal },
    PushNotRecorded { op_id: String, pushed: bool },
    OpFailed(OpRecord),
    Oplog(OplogError),
    Git(GitError),
}
