use crate::landing::{make_landing_target, squash_zone, LandingTarget};
use crate::squash::request_squash_name;
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{landing_name, LandError, Oid, Receipts, Settled, Squash};

pub(crate) fn landing_target_for<G: ?Sized + GitRefs + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    onto: &Oid,
    squash: &Squash,
    receipts: &Receipts,
) -> Result<(Settled<LandingTarget>, String, Option<String>), LandError> {
    let zone = squash_zone(git, squash)?;
    let info = git.commit_info(&squash.commit).map_err(LandError::Git)?;
    let request = request_squash_name(&info.message);
    let name = landing_name(&zone, request.as_deref());
    let target = make_landing_target(git, join, onto, squash, &info.parents, &name, receipts)?;
    Ok((target, zone, request))
}
