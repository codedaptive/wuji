#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedRecord {
    pub time: u64,
    pub zone: String,
    pub request: Option<String>,
    pub path: String,
    pub gap: bool,
    pub actor: String,
}
