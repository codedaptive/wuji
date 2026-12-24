use crate::landing::{LandingState, PublishError, RemoteStand};
use crate::origin::read_origin_judged;
use crate::squash::LandRefs;
use wuji_api::{GitHistory, GitRefs, GitRemote, LogOps};
use wuji_types::Oid;

pub(crate) fn read_judged_remote<
    G: ?Sized + GitRefs + GitRemote + GitHistory,
    L: ?Sized + LogOps,
    G2: ?Sized,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    refs: &LandRefs,
    state: &LandingState,
) -> Result<(Option<Oid>, Option<RemoteStand>), PublishError> {
    let new = &state.newest.integration;
    let (remote, landed, stand) =
        read_origin_judged(git, log, origin, refs, &state.origin_at_start, new, "publish")?;
    if landed {
        return Ok((Some(new.clone()), None));
    }
    Ok((remote, stand))
}
