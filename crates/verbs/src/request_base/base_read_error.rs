#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BaseReadError {
    Gone,
    Failed(String),
}
