use crate::Oid;

use super::FolderKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRecord {
    pub kind: FolderKind,
    pub zone: String,
    pub request: Option<String>,
    pub base: Oid,
    pub work_order_paths: Vec<String>,
    pub needed_paths: Vec<String>,
    pub parent: Option<String>,
}
