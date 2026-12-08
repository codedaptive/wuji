//! push_landing: publish's step 1, the batch's move of the remote's origin branch through push_moving.
//! No sibling unit test: it lists local refs and pushes. evidence_pushes lists the evidence refs and push_moving
//! pushes them with the branch; covered by tests/publish_zit, as push_moving's header lists (publishing.rs,
//! kills.rs, evidence.rs).

use crate::landing::{evidence_pushes, push_moving, LandingState, PublishError, PushResult};
use crate::squash::LandRefs;
use gitio::Git;
use std::iter::once;
use std::path::Path;

/// The evidence refs of the batch tip (the newest member's integration), then of each member's squash in landing
/// order (evidence_pushes), pushed with the move from expected = the state's origin_at_start to new = the newest
/// member's integration under its change ID (push_moving, which answers). Listing the refs failing is Git.
pub(crate) fn push_landing(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
    actor: &str,
) -> Result<PushResult, PublishError> {
    let commits = once(&state.newest.integration).chain(state.members().map(|member| &member.squash));
    let evidence = evidence_pushes(git, commits).map_err(PublishError::Git)?;
    push_moving(git, common, refs, &state.origin_at_start, &state.newest.integration, &state.newest.change_id, evidence, actor)
}
