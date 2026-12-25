use wuji_types::Oid;

use crate::release::plan::{BranchState, ReleaseStore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SettledCopy {
    pub store: ReleaseStore,
    pub branch: String,
    pub state: BranchState,
    pub id: Oid,
}
