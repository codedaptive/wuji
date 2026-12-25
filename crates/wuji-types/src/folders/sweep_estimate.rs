#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepEstimate {
    pub bytes: u64,
    pub reason: Option<String>,
}
