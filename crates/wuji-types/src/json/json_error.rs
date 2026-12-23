#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonError {
    EndOfInput,
    Invalid(String),
}
