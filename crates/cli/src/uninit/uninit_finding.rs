#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UninitFinding {
    pub check: u8,
    pub name: String,
    pub line: String,
    pub next: String,
}
