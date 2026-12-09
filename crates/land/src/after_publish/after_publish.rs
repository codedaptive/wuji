//! after_publish: every zone moved onto the origin a publish left, with no receipts.
//! No unit test: it is after_publish_settling with a matcher that matches nothing; that form's header names its
//! unit tests, and tests/after_publish_zit (zone_moves.rs, merge_landing.rs, replayed_source.rs,
//! replay_provenance.rs, record_consumed.rs, replay_drop.rs, restored_zone_ref.rs, squash_ref_replaced.rs,
//! source_not_read.rs, records_deleted.rs, older_squash.rs, and receipts.rs's
//! after_publish_settles_each_zones_receipts) covers it in a throwaway repository.

use crate::after_publish::{after_publish_settling, AfterPublishError, ZoneMove, ZoneRequests};
use crate::squash::LandRefs;
use gitio::Git;
use join::Receipts;
use std::path::Path;

/// after_publish_settling with no receipts: nothing settles, so each answer is the ZoneMove alone, moved and
/// refused as that form says.
pub fn after_publish(
    git: &Git,
    refs: &LandRefs,
    published: &ZoneRequests,
    others: &[ZoneRequests],
    actor: &str,
) -> Result<Vec<ZoneMove>, AfterPublishError> {
    let moves = after_publish_settling(git, refs, published, others, actor, &Receipts(&|_: &Path| false))?;
    Ok(moves.into_iter().map(|settled| settled.answer).collect())
}
