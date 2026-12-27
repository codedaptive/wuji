use super::{BranchView, ReleaseOutcome};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StoreView {
    pub store: String,
    pub reachable: bool,
    pub result: Option<ReleaseOutcome>,
    pub branches: Vec<BranchView>,
}
