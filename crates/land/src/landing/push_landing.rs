//! push_landing: publish's step 1, the batch's move of the remote's origin branch through push_moving.
//! No sibling unit test: it lists local refs and pushes. evidence_pushes lists the evidence refs and push_moving
//! pushes them with the branch; covered by tests/publish_zit, as push_moving's header lists (publishing.rs,
//! kills.rs, evidence.rs, catch_up.rs).

use crate::landing::{evidence_pushes, push_moving, LandingState, PublishError, PushResult, PushStepError};
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use std::iter::once;
use std::path::Path;

/// The evidence refs of the batch tip (the newest member's integration), then of each member's squash in landing
/// order (evidence_pushes), pushed with the move to new = the newest member's integration, leased at `lease` (the
/// state's origin_at_start for a plain push, the remote's found tip or None for a catch-up), under its change ID,
/// with expected = origin_at_start, a refusal that leaves the remote moved judged against it (push_moving, which
/// answers, a push intent close failing included as NotRecorded). Listing the refs failing is Git.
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
    let (expected, new) = (&state.origin_at_start, &state.newest.integration);
    push_moving(git, common, refs, expected, lease, true, new, &state.newest.change_id, evidence, actor)
}
