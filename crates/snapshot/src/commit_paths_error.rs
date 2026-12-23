use wuji_types::Oid;
use std::path::PathBuf;

#[derive(Debug)]
pub enum CommitPathsError {
    Absolute { path: PathBuf },
    ParentPart { path: PathBuf },
    ThroughSymlink { path: PathBuf, link: PathBuf },
    Ancestor { path: PathBuf, error: std::io::Error },
    NotAdded { path: PathBuf },
    Paths(wuji_types::TreeWithPathsRefusal),
    Git(wuji_types::GitError),
    IndexNotSet { commit: Oid, error: wuji_types::IndexTreeError },
}

impl std::error::Error for CommitPathsError {}
