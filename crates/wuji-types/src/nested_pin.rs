use crate::Oid;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPin {
    pub path: PathBuf,
    pub commit: Oid,
}
