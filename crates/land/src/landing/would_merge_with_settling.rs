use crate::landing::{landing_target_for, would_merge_step, LandError, WouldMergeWith};
use crate::squash::{extend_settled, read_tip, LandRefs, Squash};
use std::ops::ControlFlow;
use wuji_api::{GitHistory, GitObjects, GitRefs, JoinOps};
use wuji_types::{Receipts, Settled};

pub fn would_merge_with_settling<G: ?Sized + GitRefs + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
    refs: &LandRefs,
    squash: &Squash,
    with: &[Squash],
    receipts: &Receipts,
) -> Result<Settled<WouldMergeWith>, LandError> {
    let mut tip = read_tip(git, &format!("refs/heads/{}", refs.integration_branch)).map_err(LandError::Squash)?;
    let mut settled = Vec::new();
    for (step, sq) in std::iter::once(squash).chain(with).enumerate() {
        let (target, _zone, _request) = landing_target_for(git, join, &tip, sq, receipts)?;
        extend_settled(&mut settled, target.settled);
        match would_merge_step(step + 1, &sq.commit, target.answer) {
            ControlFlow::Continue(next) => tip = next,
            ControlFlow::Break(answer) => return Ok(Settled { answer, settled }),
        }
    }
    Ok(Settled { answer: WouldMergeWith::Clean, settled })
}
