use crate::landing::{LandingState, PushResult, PushStepError};
use crate::origin::{push_guarded_origin, OriginPush};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{LandRefs, Oid};

pub(crate) fn push_landing<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
    lease: Option<&Oid>,
) -> Result<PushResult, PushStepError> {
    let push = OriginPush {
        refs,
        actor,
        change_id: &state.newest.change_id,
        expected: &state.origin_at_start,
        new: &state.newest.integration,
        verb: "publish",
    };
    push_guarded_origin(git, log, origin, &push, lease)
}
