#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineError {
    Torn,
    Malformed(String),
}
