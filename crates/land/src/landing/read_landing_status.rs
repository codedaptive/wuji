use crate::landing::{open_push_intent_of, read_push_intent, read_resolved_landing_state, LandingStatus, PublishError};
use crate::squash::LandRefs;
use wuji_api::{FileSystem, GitRefs, GitRepo, LogOps};

pub fn read_landing_status<G: ?Sized + GitRepo + GitRefs, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    refs: &LandRefs,
) -> Result<Option<LandingStatus>, PublishError> {
    let common = git.common_dir().map_err(PublishError::Git)?;
    let Some(state) = read_resolved_landing_state(git, fs, &common, refs)? else {
        return Ok(None);
    };
    let open_push = open_push_intent_of(read_push_intent(log, refs, &state.newest.integration)?);
    Ok(Some(LandingStatus {
        change_id: state.newest.change_id,
        zone: state.newest.zone,
        squash: state.newest.squash,
        origin_at_start: state.origin_at_start,
        integration: state.newest.integration,
        resolution: state.newest.resolution.map(|resolution| resolution.commit),
        open_push,
    }))
}
