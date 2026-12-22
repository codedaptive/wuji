use wuji_types::Oid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpResult {
    Moved,
    Stale {
        refname: String,
        actual: Option<Oid>,
    },
    NotMoved { refs: Vec<(String, Option<Oid>)> },
    StepRefused { why: String },
}
