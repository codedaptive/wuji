use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Squash {
    pub commit: Oid,
    pub change_id: ChangeId,
    pub source: Oid,
    pub requests: Vec<String>,
}
