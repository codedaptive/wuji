use wuji_types::{ChangeId, CommitInfo, Oid};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PriorSquash {
    pub(crate) commit: Oid,
    pub(crate) info: CommitInfo,
    pub(crate) change_id: Option<ChangeId>,
    pub(crate) in_origin: bool,
}
