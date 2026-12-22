#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockRecord {
    pub pid: u32,
    pub host: String,
    pub key: String,
    pub since: u64,
    pub start: Option<u64>,
}
