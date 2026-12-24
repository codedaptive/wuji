use super::MarkedRecord;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MarkedLog {
    pub records: Vec<MarkedRecord>,
    pub torn_lines: Vec<usize>,
}
