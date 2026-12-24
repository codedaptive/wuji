use super::OpRecord;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkedRecord {
    pub record: OpRecord,
    pub values: Vec<(String, String)>,
    pub remote: Option<String>,
}
