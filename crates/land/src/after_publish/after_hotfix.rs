//! after_hotfix: every named zone moved onto the origin a hotfix publish left. No unit test: it runs git and writes
//! the op log through move_zone; decide_zone_case_tests, requests_to_rebase_tests, replay_records_tests,
//! record_moves_tests and records_op_tests cover its decisions. Covered by tests/hotfix_zit:
//! - after_hotfix.rs: every_named_zone_is_replayed_or_current_on_the_new_origin.

use crate::after_publish::{move_zone, AfterPublishError, ZoneMove, ZoneRequests};
use crate::squash::{read_tip, LandRefs};
use gitio::Git;

/// Reads the origin tip `refs/heads/<origin_branch>` once, then moves each of `zones` in order onto it, one
/// ZoneMove each. A hotfix publishes no zone, so every zone moves as after_publish moves a zone other than the
/// published one: its own commits are replayed onto origin in one op, or it is put on origin when it has none, and
/// each clean replay records the zone commit standing for each commit it replayed. A zone already on origin answers
/// Current, so a repeat moves nothing. A conflicted zone is left in place and listed with its files; the others
/// still move; an error stops the call, the zones before it already moved.
/// It takes no lock: the caller holds `land` and has run recover. Request folders are not moved here: a request
/// reaches the new origin at its join, as after any publish.
pub fn after_hotfix(
    git: &Git,
    refs: &LandRefs,
    zones: &[ZoneRequests],
    actor: &str,
) -> Result<Vec<ZoneMove>, AfterPublishError> {
    let common = git.common_dir().map_err(AfterPublishError::Git)?;
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    zones.iter().map(|zone| move_zone(git, &common, &origin, zone, false, actor)).collect()
}
