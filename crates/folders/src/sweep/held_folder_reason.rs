//! HeldFolder::reason: the kind of hold a held folder carries, read from its why.
//! held_folder_reason_tests covers it.

use super::held_reason::HeldReason;
use super::snapshot_differs::SNAPSHOT_DIFFERS;
use super::HeldFolder;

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
