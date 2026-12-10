//! HeldFolder: a gone, joined folder a ref sweep leaves alone because tearing it down would lose work.
//! held_folder_tests covers reason; tests/folders/sweeps.rs covers it through sweep_refs.

use std::path::PathBuf;

use super::held_reason::{HeldReason, SNAPSHOT_DIFFERS};

/// A gone folder whose branch has joined, held by the sweep that names it: `path` as git listed it, and `why` it is
/// held. Nothing of it is touched: its worktree entry, branch, snapshot ref and record stay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldFolder {
    pub path: PathBuf,
    pub why: String,
}

impl HeldFolder {
    /// The kind of hold, read from `why`: the snapshot-differs text gives SnapshotHoldsWork; any other text is a
    /// gitio error's, and gives Unreadable carrying it.
    pub fn reason(&self) -> HeldReason {
        if self.why == SNAPSHOT_DIFFERS {
            HeldReason::SnapshotHoldsWork
        } else {
            HeldReason::Unreadable(self.why.clone())
        }
    }
}
