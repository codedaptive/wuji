//! release_partners: takes a request off its partners, replaying its own commits onto the zone commit its partner
//! merge was made on, with no receipts. It takes no lock: the caller holds join-<zone> and has run recover.
//! No unit test: it is release_partners_settling with a matcher that matches nothing; release_partners_settling's
//! header lists the tests that cover it.

use crate::receipts::Receipts;
use crate::release_partners_settling::release_partners_settling;
use crate::{JoinRunError, ReleaseAnswer, RequestBase};
use gitio::Git;
use std::path::Path;

/// release_partners_settling with no receipts: nothing settles, so a conflicted release names every conflicted path
/// the replay leaves.
pub fn release_partners(
    git: &Git,
    zone: &str,
    request_ref: &str,
    base: &RequestBase,
    actor: &str,
) -> Result<ReleaseAnswer, JoinRunError> {
    release_partners_settling(git, zone, request_ref, base, actor, &Receipts(&|_: &Path| false))
        .map(|settled| settled.answer)
}
