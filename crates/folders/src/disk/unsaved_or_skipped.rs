use super::UnsavedCounts;
use crate::presence::Presence;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnsavedOrSkipped {
    Counts(UnsavedCounts),
    Skipped(Presence),
}
