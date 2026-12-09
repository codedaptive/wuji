//! replay_mapped: replay a request's commits onto a new base and say which zone commit stands for each, moving no
//! ref, with no receipts.
//! No unit test: it is replay_mapped_settling with a matcher that matches nothing; replay_mapped_in_tests cover the
//! decisions and the ZITs in tests/replay_mapped/main.rs cover it.

use crate::receipts::Receipts;
use crate::replay_mapped_settling::replay_mapped_settling;
use crate::{JoinError, MappedReplay};
use gitio::{Git, Oid};
use std::path::Path;

/// replay_mapped_settling with no receipts: nothing settles, so the answer is the mapped replay alone. Like replay,
/// which passes no receipts either, it has replay's outcome for the range, except that it reads no remembered
/// resolution.
pub fn replay_mapped(git: &Git, base: &Oid, tip: &str, onto: &Oid) -> Result<MappedReplay, JoinError> {
    replay_mapped_settling(git, base, tip, onto, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
