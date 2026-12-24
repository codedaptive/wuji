use wuji_types::{ChangeId, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Culprit {
    pub commit: Oid,
    pub change_id: Option<ChangeId>,
    pub zone: Option<String>,
}
