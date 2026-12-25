use super::SweepEstimate;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BelowFloor {
    pub free: u64,
    pub floor: u64,
    pub sweep: SweepEstimate,
}
