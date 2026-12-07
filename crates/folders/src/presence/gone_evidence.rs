//! GoneEvidence: what shows a folder is gone rather than out of reach.
//! Covered by presence_decision_tests and the ZITs in tests/folders/presence.rs.

use std::path::PathBuf;

/// The record's volume, and the nearest ancestor of the root that answers lstat with its volume; the two volumes
/// are equal whenever a `Presence::Gone` carries this.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoneEvidence {
    pub record_volume: u64,
    pub ancestor: PathBuf,
    pub ancestor_volume: u64,
}
