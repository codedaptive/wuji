//! HeldReason: why a ref sweep holds a gone, joined folder, and the why text of its snapshot kind.
//! A bare type; held_folder_tests covers it through HeldFolder::reason.

/// The `why` of a folder held because its last snapshot's tree differs from its branch tip's. hold_differing writes
/// it and HeldFolder::reason reads it, so the two cannot drift apart.
pub(crate) const SNAPSHOT_DIFFERS: &str = "its last snapshot holds work its branch lacks";

/// Why a gone folder whose branch has joined is held.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldReason {
    /// The folder's last snapshot holds work its branch lacks.
    SnapshotHoldsWork,
    /// gitio refused to read the snapshot or the tip commit; carries that error's text, which is the held folder's
    /// `why`.
    Unreadable(String),
}
