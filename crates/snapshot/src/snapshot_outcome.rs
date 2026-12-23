use crate::{FormatterRun, RefusedFile};
use wuji_types::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnapshotOutcome {
    pub commit: Oid,
    pub tree: Oid,
    pub written: bool,
    pub refused: Vec<RefusedFile>,
    pub formatted: Option<FormatterRun>,
}
