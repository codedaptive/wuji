//! presence_at: a folder root's presence, read from the filesystem and decided against its record's volume.
//! No unit test of its own: the decision is covered by presence_decision_tests, the wiring by the ZITs in
//! tests/folders/presence.rs.

use std::path::Path;

use super::{presence_decision, read_root_answer, Presence};

/// The presence of the folder at `root`. `record_volume` is the volume the folder's record says it was made on;
/// None for a record without one, which is never answered Gone.
pub(crate) fn presence_at(root: &Path, record_volume: Option<u64>) -> Presence {
    presence_decision(root, &read_root_answer(root), record_volume)
}
