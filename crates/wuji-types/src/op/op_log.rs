use super::OpRecord;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpLog {
    pub records: Vec<OpRecord>,
    pub torn_lines: Vec<usize>,
}
