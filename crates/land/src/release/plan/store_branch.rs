use wuji_types::Oid;

use super::{BranchState, ReleaseStore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreBranch {
    pub store: ReleaseStore,
    pub role: String,
    pub branch: String,
    pub state: BranchState,
    pub found: Option<Oid>,
}
