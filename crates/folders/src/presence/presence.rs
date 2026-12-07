//! Presence: whether a Wuji folder's root is there, gone with evidence, or cannot be reached now.
//! Covered by presence_decision_tests (each answer as data) and the ZITs in tests/folders/presence.rs.

use super::GoneEvidence;

/// One folder's presence (SPEC-folders WO-folders-8 "Three answers"). Only `Gone` may let a teardown go ahead
/// without the folder's files; `Unreachable` is never taken as gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Presence {
    /// The root answers lstat as a folder.
    Present,
    /// The root is not found and its nearest answering ancestor is on the volume the record names.
    Gone { evidence: GoneEvidence },
    /// Anything else, with why in words naming the path or volumes involved.
    Unreachable { why: String },
}
