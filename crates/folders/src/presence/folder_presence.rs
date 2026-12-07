//! folder_presence: a folder's presence, read from the filesystem and decided against its record's volume.
//! No unit test of its own: the decision is covered by presence_decision_tests, the wiring by the ZITs in
//! tests/folders/presence.rs.

use std::path::Path;

use super::{presence_decision, read_root_answer, Presence};

/// `record_volume` is the volume the folder's record says it was made on; None for a record without one, which is
/// never answered Gone.
///
/// An interim form: WO-folders-8 phase B replaces it with folder_presence(git, worktree), which reads the record
/// itself, also for a missing folder, from the folder's git dir in the store.
pub fn folder_presence(root: &Path, record_volume: Option<u64>) -> Presence {
    presence_decision(root, &read_root_answer(root), record_volume)
}
