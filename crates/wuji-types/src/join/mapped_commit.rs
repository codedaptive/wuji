use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MappedCommit {
    pub source: Oid,
    pub replayed: Oid,
}
