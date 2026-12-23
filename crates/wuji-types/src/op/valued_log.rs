use super::ValuedRecord;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValuedLog {
    pub records: Vec<ValuedRecord>,
    pub torn_lines: Vec<usize>,
}
