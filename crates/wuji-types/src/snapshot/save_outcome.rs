use crate::{RefusedFile, SavedPath};
use crate::Oid;
use crate::ChangeId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveOutcome {
    pub commit: Oid,
    pub tree: Oid,
    pub written: bool,
    pub change_id: Option<ChangeId>,
    pub refused: Vec<RefusedFile>,
    pub saved: Vec<SavedPath>,
}
