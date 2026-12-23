use crate::RefusedFile;
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedState {
    pub saved: bool,
    pub tree: Oid,
    pub refused: Vec<RefusedFile>,
}
