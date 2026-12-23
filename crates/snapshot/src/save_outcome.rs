use crate::{RefusedFile, SavedPath};
use wuji_types::Oid;
use wuji_types::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOutcome {
    pub commit: Oid,
    pub tree: Oid,
    pub written: bool,
    pub change_id: Option<ChangeId>,
    pub refused: Vec<RefusedFile>,
    pub saved: Vec<SavedPath>,
}
