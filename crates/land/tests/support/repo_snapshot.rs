#[derive(Debug, PartialEq, Eq)]
pub struct RepoSnapshot {
    pub(crate) refs: Vec<u8>,
    pub(crate) status: Vec<u8>,
    pub(crate) index: Vec<u8>,
    pub(crate) oplog: Option<Vec<u8>>,
}
