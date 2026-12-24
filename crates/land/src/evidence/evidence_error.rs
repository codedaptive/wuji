use wuji_types::{GitError, OplogError};

#[derive(Debug)]
pub enum EvidenceError {
    BadName { name: String },
    BadDetail { detail: String },
    Git(GitError),
    Oplog(OplogError),
}
