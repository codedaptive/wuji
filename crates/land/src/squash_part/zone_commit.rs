use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZoneCommit {
    pub(crate) commit: Oid,
    pub(crate) request: Option<String>,
    pub(crate) merge: bool,
}
