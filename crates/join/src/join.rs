//! join: joins a request ref to its zone, with no receipts. It takes no lock: the caller holds join-<zone> and has
//! run recover.
//! No unit test: it is join_settling with a matcher that matches nothing; join_settling's header lists the tests
//! that cover it.

use crate::join_settling::join_settling;
use crate::receipts::Receipts;
use crate::{JoinAnswer, JoinRunError};
use gitio::Git;
use std::path::Path;

/// join_settling with no receipts: nothing settles, so the answer is the join alone.
pub fn join(git: &Git, folder: &Path, zone: &str, request_ref: &str, actor: &str) -> Result<JoinAnswer, JoinRunError> {
    join_settling(git, folder, zone, request_ref, actor, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
