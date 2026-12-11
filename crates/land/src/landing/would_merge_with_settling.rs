//! would_merge_with_settling: whether a squash and further squashes merge into integration in order, each onto the
//! result of the one before, by land_batch_with's own merge step (landing_target_for), each step's receipt paths
//! settled to the tip it merges onto.
//! No unit test: it runs git; would_merge_step_tests covers its step answers, extend_settled_tests the union and
//! join's settle_in_tests the settling. In a throwaway repository, tests/squash_zit/receipt_cases.rs covers it
//! (would_merge_with_settles_against_the_running_result), and tests/squash_zit/would_merge_with_cases.rs with no
//! receipts: ordered_squashes_merge_cleanly, second_squash_conflicts_with_first_result and
//! preview_leaves_refs_and_reachable_objects_unchanged.

use crate::landing::{landing_target_for, would_merge_step, LandError, WouldMergeWith};
use crate::squash::{extend_settled, read_tip, LandRefs, Squash};
use gitio::Git;
use join::{Receipts, Settled};
use std::ops::ControlFlow;

/// Merges `squash`, then each of `with` in order, onto the tip of `refs/heads/<integration_branch>` as it is now
/// (not origin: it reads no landing state, so it answers whatever integration holds), as successive landings would:
/// each step fast-forwards when the squash's only parent is the tip, else merges it into the tip with the tip as
/// attribute source, settles the conflicted paths `receipts` matches to the tip's side and writes the merge commit,
/// which becomes the next step's tip. With `with` empty it merges the one squash as land_batch_with would. Clean
/// when every step merges; Conflicted naming the first step that does not (numbered from 1). `settled` names the
/// paths settled by every step run, up to and including a conflicted one, each once, in the order first settled.
/// It moves no ref; the merge commits it writes are reached by nothing. NoZone when a squash carries no Wuji-Zone
/// trailer.
pub fn would_merge_with_settling(
    git: &Git,
    refs: &LandRefs,
    squash: &Squash,
    with: &[Squash],
    receipts: &Receipts,
) -> Result<Settled<WouldMergeWith>, LandError> {
    let mut tip = read_tip(git, &format!("refs/heads/{}", refs.integration_branch)).map_err(LandError::Squash)?;
    let mut settled = Vec::new();
    for (step, sq) in std::iter::once(squash).chain(with).enumerate() {
        let (target, _zone, _request) = landing_target_for(git, &tip, sq, receipts)?;
        extend_settled(&mut settled, target.settled);
        match would_merge_step(step + 1, &sq.commit, target.answer) {
            ControlFlow::Continue(next) => tip = next,
            ControlFlow::Break(answer) => return Ok(Settled { answer, settled }),
        }
    }
    Ok(Settled { answer: WouldMergeWith::Clean, settled })
}
