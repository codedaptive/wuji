use std::path::PathBuf;

use crate::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attempt {
    pub k: u32,
    pub branch: String,
    pub tip: Oid,
    pub folder: Option<PathBuf>,
}
