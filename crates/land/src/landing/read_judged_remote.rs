use crate::landing::{LandingState, PublishError, RemoteStand};
use crate::origin::read_origin_judged;
use crate::squash::LandRefs;
use gitio::{Git, Oid};
use std::path::Path;

pub(crate) fn read_judged_remote(
    git: &Git,
    common: &Path,
    refs: &LandRefs,
    state: &LandingState,
) -> Result<(Option<Oid>, Option<RemoteStand>), PublishError> {
    let new = &state.newest.integration;
    let (remote, landed, stand) = read_origin_judged(git, common, refs, &state.origin_at_start, new, "publish")?;
    if landed {
        return Ok((Some(new.clone()), None));
    }
    Ok((remote, stand))
}
