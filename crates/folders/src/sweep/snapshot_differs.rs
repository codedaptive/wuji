//! SNAPSHOT_DIFFERS: the why text of a gone, joined folder a ref sweep holds because its last snapshot differs.
//! A bare const; held_folder_reason_tests covers it through HeldFolder::reason, and tests/folders/sweeps.rs through
//! sweep_refs.

/// The `why` of a folder held because its last snapshot's tree differs from its branch tip's. hold_differing writes
/// it and HeldFolder::reason reads it, so the two cannot drift apart.
pub(crate) const SNAPSHOT_DIFFERS: &str = "its last snapshot holds work its branch lacks";
