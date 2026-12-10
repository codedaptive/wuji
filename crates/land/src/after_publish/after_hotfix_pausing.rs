//! after_hotfix_pausing: after_hotfix_settling, with the paused replay of each zone left in place.
//! No unit test: it runs git and writes the op log through move_zone; paused_replay_tests and split_pauses_tests
//! cover its pauses, and after_hotfix_settling's tests the moves. Covered by tests/hotfix_zit (pausing.rs).

use crate::after_publish::{move_zone, split_pauses, AfterPublishError, ZoneMove, ZoneReplayPause, ZoneRequests};
use crate::squash::{read_tip, LandRefs};
use gitio::Git;
use join::{Receipts, Settled};

/// The same call as after_hotfix_settling: it reads the same origin, moves the same zones in the same order and
/// writes the same ops and records, and its first list is what after_hotfix_settling answers. The second list holds
/// one ZoneReplayPause per ZoneMove::Conflicted, in the same order: the zone left in place, its conflicted commit,
/// tree and files, the commits still to replay, and the commits replayed so far with their mapping and the record
/// writes its clean move would make (a hotfix publishes no zone, so no deletes). For a paused zone nothing moves
/// and nothing is written: its branch stays at the tip the replay read, its records stay as they were and no op is
/// written for it; building its pause only reads its records.
pub fn after_hotfix_pausing(
    git: &Git,
    refs: &LandRefs,
    zones: &[ZoneRequests],
    actor: &str,
    receipts: &Receipts,
) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError> {
    let common = git.common_dir().map_err(AfterPublishError::Git)?;
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    zones
        .iter()
        .map(|zone| move_zone(git, &common, &origin, zone, false, true, actor, receipts))
        .collect::<Result<Vec<_>, _>>()
        .map(split_pauses)
}
