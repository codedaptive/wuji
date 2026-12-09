//! paused_replay: the ZoneReplayPause a conflicted zone replay leaves. paused_replay_tests covers it.

use crate::after_publish::ZoneReplayPause;
use gitio::Oid;
use join::{MappedReplay, ReplayResult};
use oplog::RefMove;

/// None for a Clean replay. For a Conflicted one, the pause of `zone` read at `tip` and replayed onto `origin`:
/// the replay's conflicted commit, replayed tip, remaining commits, tree and files, its mapped commits, and the
/// record `deletes` and `writes` the caller worked out for the zone.
pub(crate) fn paused_replay(
    zone: &str,
    tip: &Oid,
    origin: &Oid,
    replay: &MappedReplay,
    deletes: Vec<RefMove>,
    writes: Vec<RefMove>,
) -> Option<ZoneReplayPause> {
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = &replay.result else {
        return None;
    };
    Some(ZoneReplayPause {
        zone: zone.to_string(),
        tip: tip.clone(),
        origin: origin.clone(),
        commit: commit.clone(),
        replayed_tip: replayed_tip.clone(),
        tree: tree.clone(),
        files: files.clone(),
        remaining: remaining.clone(),
        mapped: replay.mapped.clone(),
        deletes,
        writes,
    })
}
