#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    pub verb: Option<String>,
    pub reason: String,
    pub json: bool,
}
