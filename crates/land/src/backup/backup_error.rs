use wuji_types::{GitError, LockError, OpRecord, OplogError, PushRefusal};

#[derive(Debug)]
pub enum BackupError {
    Host(LockError),
    BadHost(String),
    Git(GitError),
    Refused { refname: String, refusal: PushRefusal },
    Oplog(OplogError),
    OpFailed(OpRecord),
    OpRepeated(OpRecord),
    IntentOpen(OpRecord),
}
