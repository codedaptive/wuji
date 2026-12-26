use super::absorb_held;
use wuji_api::{GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{AbsorbAnswer, JoinRunError, Oid};

#[allow(clippy::too_many_arguments)]
pub fn absorb<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory, L: ?Sized + LogOps>(
    git: &G,
    log: &L,
    zone: &str,
    request_ref: &str,
    base: &Oid,
    tree: &Oid,
    paths: &[String],
    actor: &str,
) -> Result<AbsorbAnswer, JoinRunError> {
    let t = git
        .read_ref(request_ref)
        .map_err(JoinRunError::Git)?
        .ok_or_else(|| JoinRunError::RequestMissing(request_ref.to_string()))?;
    let zone_ref = format!("refs/heads/zone/{zone}");
    let zone_tip =
        git.read_ref(&zone_ref).map_err(JoinRunError::Git)?.ok_or(JoinRunError::ZoneMissing(zone_ref))?;
    let held_why = "the commit that last touched these lines is already in the zone";
    absorb_held(git, log, request_ref, &t, &zone_tip, held_why, base, tree, paths, actor)
}
