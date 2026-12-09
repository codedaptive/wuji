//! squash_part_with_commit_hooks_settling: part of a zone squashed onto origin, a reviewer's fix folded into the
//! squash that is out or the zone's work less the requests held back, its receipt paths settled. The commits taken
//! are put first on the zone when they are not, and the squash is made from the last of them exactly as
//! squash_with_commit_hooks_settling makes it from the zone tip. It takes no lock: the caller holds `land`, then
//! `join-<zone>`, and has run recover.
//! No unit test: it runs git, the hooks and the op log; taken_commits_tests, decide_order_tests and
//! squash_part_op_tests cover its decisions. Covered by tests/squash_part_zit/reorder_cases.rs
//! (squash_part_reorders_with_settled_receipts) and, through squash_part_with_commit_hooks, by tests/squash_part_zit:
//! not_moved_cases.rs (the zone not moved, repeat Same), refusal_cases.rs (NotJoined, NoSquashOut, Landing,
//! MergeInZone, SourceNotInZone, nothing moved) and reorder_cases.rs (a new order, ReorderConflicted).

use crate::squash::{squash_bounds, LandRefs};
use crate::squash_part::{
    check_squash_out, decide_order, read_zone_commits, squash_in_place, squash_reordered, taken_commits, SquashPart,
    SquashPartAnswer, SquashPartError,
};
use gitio::Git;
use join::{Receipts, Settled};

/// Reads origin's tip, the zone tip and their merge base as squash reads them, and the zone's commits C1..Cn after
/// the base, oldest first. A merge among them is MergeInZone. The squash at `refs/wuji/squash/<zone>` in the landing
/// in flight is Landing; for a fix, none or a published one is NoSquashOut, and one whose Wuji-Squash-Of the zone
/// holds neither itself nor as its replay record is SourceNotInZone. The commits taken (taken_commits): a request
/// no commit carries is NotJoined. Each of those refusals moves nothing and settles nothing.
///
/// When no commit left out lies below a taken one (decide_order), the zone is not moved: the squash is made from P,
/// the last taken commit (base when none is), with base squash_base(origin, P), and recorded by its own
/// `land-squash` op: Squashed with squash_with_commit_hooks' answer. Otherwise squash_reordered puts the zone in its
/// new order and squashes from P, the replay of the last taken commit: a conflicting replay is ReorderConflicted,
/// a new tip whose tree differs from the old tip's at a path that did not settle ReorderMismatch, an Answered squash
/// Squashed, each moving nothing; a new squash commit and the zone's move are one `land-squash-part` op:
/// Reordered. `message` leads the squash message as squash_with_commit_hooks' does.
///
/// Each replay of the new order settles each conflicted path `receipts` matches to the running tip, and the squash
/// settles each to origin's side (squash_commit). The answer comes with the paths so settled, each once, in the
/// order first settled: the reorder's, then the squash's.
pub fn squash_part_with_commit_hooks_settling(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    part: &SquashPart,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashPartAnswer>, SquashPartError> {
    let refusal = |answer| Ok(Settled { answer, settled: Vec::new() });
    let bounds = squash_bounds(git, refs, zone)?;
    let (origin, tip, base) = &bounds;
    let commits = read_zone_commits(git, base, tip)?;
    if let Some(merge) = commits.iter().find(|c| c.merge) {
        return refusal(SquashPartAnswer::MergeInZone { commit: merge.commit.clone() });
    }
    let held = match check_squash_out(git, zone, part, origin, tip)? {
        Ok(held) => held,
        Err(answer) => return refusal(answer),
    };
    let order = match taken_commits(&commits, part, held.as_ref()) {
        Ok(taken) => decide_order(&taken),
        Err(request) => return refusal(SquashPartAnswer::NotJoined { request }),
    };
    if !order.replay.is_empty() {
        return squash_reordered(git, zone, &bounds, &commits, &order, (actor, message), receipts);
    }
    let source = order.last_taken.map_or_else(|| base.clone(), |i| commits[i].commit.clone());
    let Settled { answer, settled } = squash_in_place(git, zone, origin, source, actor, message, receipts)?;
    Ok(Settled { answer: SquashPartAnswer::Squashed(answer), settled })
}
