use crate::squash::{
    record_squash, squash_bounds, squash_commit, HookedCommitSquashError, LandRefs, SquashAnswer, SquashStep,
};
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, JoinOps, LogOps};
use wuji_types::{Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub fn squash_with_commit_hooks_settling<
    G: ?Sized + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashAnswer>, HookedCommitSquashError> {
    let (origin, source, base) = squash_bounds(git, refs, zone)?;
    let Settled { answer, settled } = squash_commit(git, log, join, zone, &origin, source, &base, message, receipts)?;
    let answer = match answer {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(log, "land-squash", new, actor)?,
    };
    Ok(Settled { answer, settled })
}
