use std::{collections::BTreeMap, path::PathBuf};
use wuji_types::{Oid, TreeEntryKind};

#[derive(Default)]
pub(crate) struct FolderMovePlan {
    pub index: BTreeMap<String, (TreeEntryKind, Oid)>,
    pub refused: Vec<PathBuf>,
    pub receipts: Vec<PathBuf>,
    pub writes: Vec<(String, Option<(TreeEntryKind, Oid)>)>,
}
