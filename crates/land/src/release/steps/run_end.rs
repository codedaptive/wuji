use crate::release::plan::{PinnedNext, ReleaseOutcome, RunEnding, StoreBranch};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunEnd {
    pub outcome: ReleaseOutcome,
    pub ending: RunEnding,
    pub finishes: Option<String>,
    pub branches: Vec<StoreBranch>,
    pub next: Option<PinnedNext>,
}
