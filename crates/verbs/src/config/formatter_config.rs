#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatterConfig {
    pub command: Vec<String>,
    pub timeout_seconds: u64,
}
