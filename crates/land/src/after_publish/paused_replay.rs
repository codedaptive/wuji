//! paused_replay: the ZoneReplayPause a conflicted zone replay leaves. paused_replay_tests covers it.

use crate::after_publish::{conflicted_pause, ZoneReplayPause};
use gitio::Oid;
use join::{MappedReplay, ReplayResult};
use oplog::RefMove;
use std::path::PathBuf;

/// None for a Clean replay. For a Conflicted one, the pause of `zone` read at `tip` and replayed onto `origin`
/// (conflicted_pause): the replay's conflicted commit, replayed tip, remaining commits, tree and files, its mapped
/// commits, the record `deletes` and `writes` the caller worked out for the zone, and the paths `resolved` in earlier
/// rounds.
pub(crate) fn paused_replay(
    zone: &str,
    tip: &Oid,
    origin: &Oid,
    replay: &MappedReplay,
    deletes: Vec<RefMove>,
    writes: Vec<RefMove>,
    resolved: Vec<PathBuf>,
) -> Option<ZoneReplayPause> {
    let ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } = &replay.result else {
        return None;
    };
    Some(conflicted_pause(
        zone.to_string(),
        tip.clone(),
        origin.clone(),
        commit.clone(),
        replayed_tip.clone(),
        tree.clone(),
        files.clone(),
        resolved,
        remaining.clone(),
        replay.mapped.clone(),
        deletes,
        writes,
    ))
}
