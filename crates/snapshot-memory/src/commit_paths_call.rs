use std::path::PathBuf;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitPathsCall {
    pub parent: Oid,
    pub paths: Vec<PathBuf>,
    pub message: String,
}
