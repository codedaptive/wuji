//! after_hotfix: every named zone moved onto the origin a hotfix publish left, with no receipts.
//! No unit test: it is after_hotfix_settling with a matcher that matches nothing; that form's header names its unit
//! tests, and tests/hotfix_zit (after_hotfix.rs: every_named_zone_is_replayed_or_current_on_the_new_origin) covers
//! it in a throwaway repository.

use crate::after_publish::{after_hotfix_settling, AfterPublishError, ZoneMove, ZoneRequests};
use crate::squash::LandRefs;
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// after_hotfix_settling with no receipts: nothing settles, so each answer is the ZoneMove alone, moved and refused
/// as that form says.
pub fn after_hotfix(
    git: &Git,
    refs: &LandRefs,
    zones: &[ZoneRequests],
    actor: &str,
) -> Result<Vec<ZoneMove>, AfterPublishError> {
    let moves = after_hotfix_settling(git, refs, zones, actor, &Receipts(&|_: &Path| false))?;
    Ok(moves.into_iter().map(|settled| settled.answer).collect())
}
