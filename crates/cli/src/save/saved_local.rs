use wuji_types::{FormatterRun, SaveOutcome};

use crate::join::PendingMove;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedLocal {
    pub saved: SaveOutcome,
    pub formatted: Option<FormatterRun>,
    pub finished: Option<PendingMove>,
    pub moved: Option<String>,
}
