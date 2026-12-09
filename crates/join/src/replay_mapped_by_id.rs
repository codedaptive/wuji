//! replay_mapped_by_id: replay_mapped for a tip given by commit id, so a commit no ref names can be replayed and
//! mapped, moving no ref, with no receipts.
//! No unit test: it is replay_mapped_by_id_settling with a matcher that matches nothing; the ZITs (by_id_*) in
//! tests/replay_mapped/main.rs cover it.

use crate::receipts::Receipts;
use crate::replay_mapped_by_id_settling::replay_mapped_by_id_settling;
use crate::{JoinError, MappedReplay};
use gitio::{Git, Oid};
use std::path::Path;

/// replay_mapped_by_id_settling with no receipts: nothing settles, so the answer is the mapped replay alone.
pub fn replay_mapped_by_id(git: &Git, base: &Oid, tip: &Oid, onto: &Oid) -> Result<MappedReplay, JoinError> {
    replay_mapped_by_id_settling(git, base, tip, onto, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
