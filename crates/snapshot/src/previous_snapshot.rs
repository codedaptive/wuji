use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PreviousSnapshot {
    pub commit: Oid,
    pub tree: Oid,
}
