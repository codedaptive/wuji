//! Removed: what remove_set_aside found the folder to be when it removed it.
//! A bare type; the removal ZITs in tests/folders/removal.rs cover each answer.

use crate::presence::GoneEvidence;

/// remove_set_aside's answer: the folder was present and is removed, or was gone (deleted by hand) and its entry and refs are
/// removed, with the evidence that showed it gone. cli shows it as the JSON `presence` (`present`, `gone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removed {
    /// The folder was there; its files, entry and refs are removed.
    Present,
    /// The folder was already deleted by hand; its entry and refs are removed.
    Gone { evidence: GoneEvidence },
}
