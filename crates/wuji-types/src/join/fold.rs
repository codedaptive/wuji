use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fold {
    pub path: String,
    pub start: usize,
    pub count: usize,
    pub commit: Oid,
    pub into: Oid,
}
