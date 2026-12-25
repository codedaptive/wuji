use crate::landing::{evidence_pushes, LandingState, PushResult, PushStepError};
use crate::origin::{push_guarded_origin, IncomingLayout, OriginPush};
use std::iter::once;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo, LogOps};
use wuji_types::{LandRefs, Oid, PublishError};

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_landing<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitRemote,
    L: ?Sized + LogOps,
    G2: ?Sized + GitRepo + GitRefs + GitObjects + GitFolder,
    L2: LogOps,
>(
    git: &G,
    log: &L,
    origin: Option<(&G2, &L2)>,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
    lease: Option<&Oid>,
) -> Result<PushResult, PushStepError> {
    let commits = once(&state.newest.integration).chain(state.members().map(|member| &member.squash));
    let evidence = evidence_pushes(git, commits).map_err(PublishError::Git)?;
    let push = OriginPush {
        refs,
        actor,
        change_id: &state.newest.change_id,
        expected: &state.origin_at_start,
        new: &state.newest.integration,
        verb: "publish",
        layout: IncomingLayout::ByCommit,
    };
    push_guarded_origin(git, log, origin, fs, &push, lease, evidence)
}
