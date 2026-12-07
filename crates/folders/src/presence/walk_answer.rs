//! WalkAnswer: what the walk up from a missing root found.
//! Covered by presence_decision_tests (as input) and the ZITs in tests/folders/presence.rs.

use std::path::PathBuf;

/// The nearest ancestor that answered lstat, with its volume; the first ancestor whose lstat failed with an error
/// other than not found, or whose volume read failed with any error; or no ancestor that answers at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WalkAnswer {
    Ancestor { path: PathBuf, volume: u64 },
    Failed { path: PathBuf, why: String },
    NoAncestor,
}
