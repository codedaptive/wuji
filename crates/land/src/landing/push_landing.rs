use crate::origin::{push_origin, IncomingLayout, OriginPush};
use crate::landing::{evidence_pushes, LandingState, PublishError, PushResult, PushStepError};
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use std::iter::once;
use std::path::Path;

pub(crate) fn push_landing(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
    lease: Option<&Oid>,
) -> Result<PushResult, PushStepError> {
    let commits = once(&state.newest.integration).chain(state.members().map(|member| &member.squash));
    let evidence = evidence_pushes(git, commits).map_err(PublishError::Git)?;
    let push = OriginPush {
        git,
        common,
        refs,
        actor,
        change_id: &state.newest.change_id,
        expected: &state.origin_at_start,
        new: &state.newest.integration,
        verb: "publish",
        layout: IncomingLayout::ByCommit,
    };
    push_origin(&push, lease, evidence)
}
