use wuji_types::Oid;
use std::path::PathBuf;

#[derive(Debug)]
pub enum SnapshotError {
    Git(wuji_types::GitError),
    Oplog(wuji_types::OplogError),
    UnbornHead { folder: PathBuf },
    DetachedHead { folder: PathBuf },
    BadTarget { reason: String },
    BadSentence { reason: String },
    ChangeIdMissing { head: Oid },
    Trailers(wuji_types::WujiTrailerError),
    ChangeId(wuji_types::ChangeIdError),
    RefMoved(wuji_types::OpRecord),
    BranchMoved(wuji_types::OpRecord),
    OpRepeated(wuji_types::OpRecord),
    IndexNotSet { commit: Oid, error: wuji_types::GitError },
    FileSize { path: PathBuf, error: std::io::Error },
    PathNotUtf8 { path: PathBuf },
    CapMismatch { paths: Vec<PathBuf> },
}
