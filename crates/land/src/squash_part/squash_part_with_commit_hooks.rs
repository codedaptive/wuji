//! squash_part_with_commit_hooks: part of a zone squashed onto origin, a reviewer's fix folded into the squash that
//! is out or the zone's work less the requests held back. The commits taken are put first on the zone when they are
//! not, and the squash is made from the last of them exactly as squash_with_commit_hooks makes it from the zone tip.
//! It takes no lock: the caller holds `land`, then `join-<zone>`, and has run recover.
//! No unit test: it runs git, the hooks and the op log; taken_commits_tests, decide_order_tests and
//! squash_part_op_tests cover its decisions. Covered by tests/squash_part_zit through it: not_moved_cases.rs (the
//! zone not moved, repeat Same), refusal_cases.rs (NotJoined, NoSquashOut, Landing, MergeInZone, SourceNotInZone,
//! nothing moved) and reorder_cases.rs (a new order, ReorderConflicted).

use crate::squash::{
    record_squash, squash_base, squash_bounds, squash_commit, LandRefs, SquashAnswer, SquashStep,
};
use crate::squash_part::{
    check_squash_out, decide_order, read_zone_commits, squash_reordered, taken_commits, SquashPart, SquashPartAnswer,
    SquashPartError,
};
use gitio::{Git, Oid};

/// Reads origin's tip, the zone tip and their merge base as squash reads them, and the zone's commits C1..Cn after
/// the base, oldest first. A merge among them is MergeInZone. The squash at `refs/wuji/squash/<zone>` in the landing
/// in flight is Landing; for a fix, none or a published one is NoSquashOut, and one whose Wuji-Squash-Of the zone
/// holds neither itself nor as its replay record is SourceNotInZone. The commits taken (taken_commits): a request
/// no commit carries is NotJoined. Each of those refusals moves nothing.
///
/// When no commit left out lies below a taken one (decide_order), the zone is not moved: the squash is made from P,
/// the last taken commit (base when none is), with base squash_base(origin, P), and recorded by its own
/// `land-squash` op: Squashed with squash_with_commit_hooks' answer. Otherwise squash_reordered puts the zone in its
/// new order and squashes from P, the replay of the last taken commit: a conflicting replay is ReorderConflicted,
/// a new tip whose tree is not the old tip's ReorderMismatch, an Answered squash Squashed, each moving nothing; a
/// new squash commit and the zone's move are one `land-squash-part` op: Reordered. `message` leads the squash
/// message as squash_with_commit_hooks' does.
pub fn squash_part_with_commit_hooks(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    part: &SquashPart,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashPartAnswer, SquashPartError> {
    let bounds = squash_bounds(git, refs, zone)?;
    let (origin, tip, base) = &bounds;
    let commits = read_zone_commits(git, base, tip)?;
    if let Some(merge) = commits.iter().find(|c| c.merge) {
        return Ok(SquashPartAnswer::MergeInZone { commit: merge.commit.clone() });
    }
    let held = match check_squash_out(git, zone, part, origin, tip)? {
        Ok(held) => held,
        Err(answer) => return Ok(answer),
    };
    let order = match taken_commits(&commits, part, held.as_ref()) {
        Ok(taken) => decide_order(&taken),
        Err(request) => return Ok(SquashPartAnswer::NotJoined { request }),
    };
    if !order.replay.is_empty() {
        return squash_reordered(git, zone, &bounds, &commits, &order, actor, message);
    }
    let source = order.last_taken.map_or_else(|| base.clone(), |i| commits[i].commit.clone());
    squash_in_place(git, zone, origin, source, actor, message).map(SquashPartAnswer::Squashed)
}

/// The squash from `source` with base squash_base(origin, source), recorded by its own `land-squash` op when new,
/// as squash_with_commit_hooks does from the zone tip.
fn squash_in_place(
    git: &Git,
    zone: &str,
    origin: &Oid,
    source: Oid,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashAnswer, SquashPartError> {
    let base = squash_base(git, origin, &source)?;
    Ok(match squash_commit(git, zone, origin, source, &base, message)? {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(git, new, actor)?,
    })
}
