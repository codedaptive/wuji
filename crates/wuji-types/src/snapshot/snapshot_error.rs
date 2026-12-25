use crate::Oid;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SnapshotError {
    Git(crate::GitError),
    Oplog(crate::OplogError),
    UnbornHead { folder: PathBuf },
    DetachedHead { folder: PathBuf },
    BadTarget { reason: String },
    BadSentence { reason: String },
    ChangeIdMissing { head: Oid },
    Trailers(crate::WujiTrailerError),
    ChangeId(crate::ChangeIdError),
    RefMoved(crate::OpRecord),
    BranchMoved(crate::OpRecord),
    OpRepeated(crate::OpRecord),
    IndexNotSet { commit: Oid, error: crate::GitError },
    FileSize { path: PathBuf, error: std::io::Error },
    PathNotUtf8 { path: PathBuf },
    CapMismatch { paths: Vec<PathBuf> },
}
