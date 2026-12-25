use super::{BisectAnswer, Probe};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BisectReport {
    pub answer: BisectAnswer,
    pub probes: Vec<Probe>,
}
