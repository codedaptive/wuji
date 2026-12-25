use super::{Presence, UnsavedCounts};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnsavedOrSkipped {
    Counts(UnsavedCounts),
    Skipped(Presence),
}
