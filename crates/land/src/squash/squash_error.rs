use wuji_types::{ChangeIdError, GitError, Oid, OpRecord, OplogError, WujiTrailerError};

#[derive(Debug)]
pub enum SquashError {
    Git(GitError),
    Oplog(OplogError),
    Trailers(WujiTrailerError),
    ChangeId(ChangeIdError),
    RefMissing { refname: String },
    AttrSourceMissing { commit: Oid },
    Unrelated { origin: Oid, source: Oid },
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
    TrailerMissing { commit: Oid, trailer: String },
    TrailerMalformed { commit: Oid, trailer: String, value: String },
    RequestsMalformed { commit: Oid },
}
