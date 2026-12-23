use std::{collections::BTreeMap, path::PathBuf};
use wuji_types::Oid;

#[derive(Default)]
pub(crate) struct FolderMovePlan {
    pub index: BTreeMap<String, Oid>,
    pub refused: Vec<PathBuf>,
    pub receipts: Vec<PathBuf>,
    pub writes: Vec<(String, Option<Oid>)>,
}
