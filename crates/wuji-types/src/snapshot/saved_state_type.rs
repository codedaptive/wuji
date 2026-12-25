use crate::RefusedFile;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedState {
    pub saved: bool,
    pub tree: Oid,
    pub refused: Vec<RefusedFile>,
}
