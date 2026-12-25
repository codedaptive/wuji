use crate::SaveOutcome;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedWithSnapshot {
    pub outcome: SaveOutcome,
}
