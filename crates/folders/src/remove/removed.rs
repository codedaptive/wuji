//! Removed: what remove_set_aside or remove_every_folder found the folder to be when it removed it.
//! A bare type; the removal ZITs in tests/folders/removal.rs cover each answer.

use crate::presence::GoneEvidence;

/// The answer of remove_set_aside and remove_every_folder: the folder was present and is removed, or was gone (deleted by
/// hand) and its entry is removed (and, by remove_set_aside, its refs), with the evidence that showed it gone. cli shows it as the JSON
/// `presence` (`present`, `gone`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Removed {
    /// The folder was there; its files and entry are removed (and, by remove_set_aside, its refs).
    Present,
    /// The folder was already deleted by hand; its entry is removed (and, by remove_set_aside, its refs).
    Gone { evidence: GoneEvidence },
}
