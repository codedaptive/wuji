use wuji_types::Oid;

use verbs::report::ExitCode;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PushAnswer {
    pub exit: ExitCode,
    pub outcome: String,
    pub lines: Vec<String>,
    pub owner: Option<String>,
    pub next: Option<String>,
    pub remote_commit: Option<Oid>,
    pub kept: Option<String>,
    pub reason: Option<String>,
}
