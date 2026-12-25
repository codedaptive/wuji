use super::{PinnedNext, ReleaseOutcome, ReleasePlan, StoreBranch, StoreResult};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddReleaseAnswer {
    pub op_id: String,
    pub plan: Option<ReleasePlan>,
    pub branches: Vec<StoreBranch>,
    pub stores: Vec<StoreResult>,
    pub outcome: ReleaseOutcome,
    pub next: Option<PinnedNext>,
    pub notes: Vec<String>,
    pub line_whole_at_read: bool,
}
