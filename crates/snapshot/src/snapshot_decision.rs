use wuji_types::Oid;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum SnapshotDecision {
    Unchanged(Oid),
    Write,
}
