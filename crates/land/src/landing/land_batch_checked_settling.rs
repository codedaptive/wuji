use crate::landing::land_batch_with;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{BatchLandAnswer, LandError, LandRefs, Receipts, Settled, Squash};

#[allow(clippy::too_many_arguments)]
pub fn land_batch_checked_settling<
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
    actor: &str,
    receipts: &Receipts,
) -> Result<Settled<BatchLandAnswer>, LandError> {
    land_batch_with(git, log, join, fs, refs, squash, actor, receipts)
}
