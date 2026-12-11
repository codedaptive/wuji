//! landing_target_for: the target of landing a squash onto a given commit, its receipt paths settled to that
//! commit's side, and the zone named in the squash.
//! No unit test: it runs git. The fast-forward choice in make_landing_target is covered by is_fast_forward_tests;
//! squash_zone's NoZone refusal has no test. The rest is covered by the
//! landing_zit tests a_squash_on_origin_fast_forwards_integration_to_the_squash,
//! a_squash_behind_a_moved_origin_lands_as_a_merge_commit,
//! a_conflicting_squash_moves_nothing_and_writes_no_state, three_zones_append_in_order,
//! conflict_keeps_batch_and_next_zone_can_append and landing_settles_receipts_to_integration, and by the squash_zit
//! tests ordered_squashes_merge_cleanly, second_squash_conflicts_with_first_result,
//! preview_leaves_refs_and_reachable_objects_unchanged and would_merge_with_settles_against_the_running_result.

use crate::landing::{landing_name, make_landing_target, squash_zone, LandError, LandingTarget};
use crate::squash::{request_squash_name, Squash};
use gitio::{Git, Oid};
use join::{Receipts, Settled};

pub(crate) fn landing_target_for(
    git: &Git,
    onto: &Oid,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<(Settled<LandingTarget>, String, Option<String>), LandError> {
    let zone = squash_zone(git, squash)?;
    let info = git.commit_info(&squash.commit).map_err(LandError::Git)?;
    let request = request_squash_name(&info.message);
    let target =
        make_landing_target(git, onto, squash, &info.parents, &landing_name(&zone, request.as_deref()), receipts)?;
    Ok((target, zone, request))
}
