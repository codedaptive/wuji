use crate::after_publish::{move_zone, split_pauses, AfterPublishError, ZoneMove, ZoneReplayPause, ZoneRequests};
use crate::squash::{read_tip, LandRefs};
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub fn after_publish_pausing<G, L, J>(
    git: &G,
    log: &L,
    join: &J,
    refs: &LandRefs,
    published: &ZoneRequests,
    others: &[ZoneRequests],
    actor: &str,
    receipts: &Receipts,
) -> Result<(Vec<Settled<ZoneMove>>, Vec<ZoneReplayPause>), AfterPublishError>
where
    G: ?Sized + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
{
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch)).map_err(AfterPublishError::Squash)?;
    std::iter::once((published, true))
        .chain(others.iter().map(|zone| (zone, false)))
        .map(|(zone, publishing)| move_zone(git, log, join, &origin, zone, publishing, true, actor, receipts))
        .collect::<Result<Vec<_>, _>>()
        .map(split_pauses)
}
