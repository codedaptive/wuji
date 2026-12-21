use crate::RefUpdate;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayOutcome {
    Replayed(Vec<RefUpdate>),
    Conflicted,
}
