use super::OpRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValuedRecord {
    pub record: OpRecord,
    pub values: Vec<(String, String)>,
}
