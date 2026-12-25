use crate::after_publish::{move_zone, split_pauses};
use crate::squash::read_tip;
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{AfterPublishError, LandRefs, Receipts, Settled, ZoneMove, ZoneReplayPause, ZoneRequests};

pub fn after_hotfix_pausing<G, L, J>(
    git: &G,
    log: &L,
    join: &J,
    refs: &LandRefs,
    zones: &[ZoneRequests],
    actor: &str,
    receipts: &Receipts,
) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>
where
    G: ?Sized + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
{
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    zones
        .iter()
        .map(|zone| move_zone(git, log, join, &origin, zone, false, true, actor, receipts))
        .collect::<Result<Vec<_>, _>>()
        .map(split_pauses)
}
