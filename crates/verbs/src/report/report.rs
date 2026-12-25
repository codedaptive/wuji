use super::{ExitCode, OutValue};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub verb: String,
    pub exit: ExitCode,
    pub outcome: String,
    pub lines: Vec<String>,
    pub owner: Option<String>,
    pub next: String,
    pub fields: Vec<(String, OutValue)>,
}
