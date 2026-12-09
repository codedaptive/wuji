//! replay: replay a request's commits onto a new base, moving no ref, with no receipts.
//! No unit test: it is replay_settling with a matcher that matches nothing; replay_settling's header lists the
//! tests that cover it.

use crate::receipts::Receipts;
use crate::replay_settling::replay_settling;
use crate::{JoinError, ReplayResult};
use gitio::{Git, Oid};
use std::path::Path;

/// replay_settling with no receipts: nothing settles, so the answer is the replay alone.
pub fn replay(git: &Git, base: &Oid, tip: &str, onto: &Oid) -> Result<ReplayResult, JoinError> {
    replay_settling(git, base, tip, onto, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
