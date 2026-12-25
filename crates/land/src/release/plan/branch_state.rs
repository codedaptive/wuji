#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BranchState {
    Absent,
    Created,
    Present,
    Stale,
    Divergent,
    Unknown,
}
