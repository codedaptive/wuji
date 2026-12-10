//! HeldReason: why a ref sweep holds a gone, joined folder.
//! A bare type; held_folder_reason_tests covers it through HeldFolder::reason.

/// Why a gone folder whose branch has joined is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldReason {
    /// The folder's last snapshot holds work its branch lacks.
    SnapshotHoldsWork,
    /// gitio refused to read the snapshot or the tip commit; carries that error's text, which is the held folder's
    /// `why`.
    Unreadable(String),
}
