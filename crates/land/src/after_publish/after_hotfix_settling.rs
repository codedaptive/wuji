//! after_hotfix_settling: every named zone moved onto the origin a hotfix publish left, each replay settling its
//! receipt paths. No unit test: it runs git and writes the op log through move_zone; decide_zone_case_tests,
//! requests_to_rebase_tests, replay_records_tests, record_moves_tests and records_op_tests cover its decisions.
//! Covered by tests/hotfix_zit:
//! - after_hotfix.rs: every_named_zone_is_replayed_or_current_on_the_new_origin with no receipts, and
//!   after_hotfix_settles_receipts_per_zone with receipts.

use crate::after_publish::{move_zone, split_pauses, AfterPublishError, ZoneMove, ZoneRequests};
use crate::squash::{read_tip, LandRefs};
use gitio::Git;
use join::{Receipts, Settled};

/// Reads the origin tip `refs/heads/<origin_branch>` once, then moves each of `zones` in order onto it, one
/// ZoneMove each. A hotfix publishes no zone, so every zone moves as after_publish_settling moves a zone other than
/// the published one: its own commits are replayed onto origin in one op, or it is put on origin when it has none,
/// and each clean replay records the zone commit standing for each commit it replayed. A zone already on origin
/// answers Current, so a repeat moves nothing. A conflicted zone is left in place and listed with its files, with
/// no pause built (after_hotfix_pausing builds them); the others still move; an error stops the call, the zones
/// before it already moved.
///
/// Every replay settles each conflicted path `receipts` matches to the running tip, starting at origin, so a zone
/// whose conflicts all settle moves as a clean one. Each ZoneMove comes with its own settled list, each path once
/// in the order first settled, empty when none settled; a conflicted zone lists only the paths left conflicted,
/// beside the paths settled up to and in its conflicting commit.
///
/// It takes no lock: the caller holds `land` and has run recover. Request folders are not moved here: a request
/// reaches the new origin at its join, as after any publish.
pub fn after_hotfix_settling(
    git: &Git,
    refs: &LandRefs,
    zones: &[ZoneRequests],
    actor: &str,
    receipts: &Receipts,
) -> Result<Vec<Settled<ZoneMove>>, AfterPublishError> {
    let common = git.common_dir().map_err(AfterPublishError::Git)?;
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    zones
        .iter()
        .map(|zone| move_zone(git, &common, &origin, zone, false, false, actor, receipts))
        .collect::<Result<Vec<_>, _>>()
        .map(|moves| split_pauses(moves).0)
}
