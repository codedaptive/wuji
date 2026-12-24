use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZoneRecord {
    pub refname: String,
    pub commit: Oid,
    pub behind: bool,
}
