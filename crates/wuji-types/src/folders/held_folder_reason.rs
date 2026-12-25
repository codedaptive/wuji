use super::held_reason::HeldReason;
use super::snapshot_differs::SNAPSHOT_DIFFERS;
use super::HeldFolder;

impl HeldFolder {
    pub fn reason(&self) -> HeldReason {
        if self.why == SNAPSHOT_DIFFERS {
            HeldReason::SnapshotHoldsWork
        } else {
            HeldReason::Unreadable(self.why.clone())
        }
    }
}
