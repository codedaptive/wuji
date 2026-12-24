use crate::landing::{land_batch_with_target, BatchLandAnswer, LandError, LandingTarget};
use crate::squash::{LandRefs, Squash};
use std::ops::ControlFlow;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub(crate) fn land_batch_with<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
    R,
>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    squash: &Squash,
    actor: &str,
    receipts: &Receipts,
    gate: impl Fn(&Oid) -> Result<ControlFlow<R>, LandError>,
) -> Result<Result<Settled<BatchLandAnswer>, R>, LandError> {
    let target = |_: &Oid, _: &str, target| {
        Ok(match target {
            LandingTarget::Commit(commit) => ControlFlow::Continue((commit, None)),
            LandingTarget::Conflicted { files, .. } => ControlFlow::Break(BatchLandAnswer::Conflicted { files }),
        })
    };
    land_batch_with_target(git, log, join, fs, refs, squash, actor, receipts, gate, target)
}
