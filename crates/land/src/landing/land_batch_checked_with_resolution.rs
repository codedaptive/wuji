use crate::landing::{land_batch_with_target, resolved_target};
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{LandError, LandRefs, Oid, Receipts, ResolvedLandAnswer, Settled, Squash};

#[allow(clippy::too_many_arguments)]
pub fn land_batch_checked_with_resolution<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    squash: &Squash,
    resolution: &Oid,
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<ResolvedLandAnswer>, LandError> {
    let target = |onto: &Oid, name: &str, target| resolved_target(git, onto, squash, name, resolution, target);
    land_batch_with_target(git, log, join, fs, refs, squash, actor, receipts, target)
}
