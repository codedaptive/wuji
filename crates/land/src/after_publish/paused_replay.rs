use crate::after_publish::{conflicted_pause, ZoneReplayPause};
use std::path::PathBuf;
use wuji_types::{MappedReplay, Oid, RefMove, ReplayResult};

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
