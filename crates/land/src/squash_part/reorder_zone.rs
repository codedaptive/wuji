//! reorder_zone: a zone's commits replayed one by one into the order decide_order chose, moving no ref.
//! No unit test: it runs git and join; decide_order_tests covers the order. Covered by
//! tests/squash_part_zit/reorder_cases.rs through squash_part_with_commit_hooks.

use super::replay_one::replay_one;
use crate::squash::SquashError;
use crate::squash_part::{Reorder, SquashPartAnswer, SquashPartError, ZoneCommit, ZoneOrder};
use gitio::{Git, Oid};
use join::ReplayResult;

/// Replays `order.replay` in turn, each commit alone from its parent onto the running tip, which starts at Ck
/// (`commits[kept - 1]`, or `base` when `kept` is 0). A commit's parent is the one before it in `commits`, or `base`
/// for the first: the zone holds no merge, so base..tip is one parent chain. A clean replay moves the running tip and
/// adds its mapped commits; a conflict is Err(ReorderConflicted) naming the commit, its request and the files. The
/// new tip's tree must be `tip`'s, else Err(ReorderMismatch) with both trees. `source` is the running tip after the
/// last taken commit: its replay, or the tip before it when it was dropped as emptied. A git failure is
/// SquashError::Git, as Squash; a replay that fails is Join.
pub(crate) fn reorder_zone(
    git: &Git,
    commits: &[ZoneCommit],
    order: &ZoneOrder,
    base: &Oid,
    tip: &Oid,
) -> Result<Result<Reorder, SquashPartAnswer>, SquashPartError> {
    let before = |i: usize| i.checked_sub(1).map_or(base, |p| &commits[p].commit);
    let mut running = before(order.kept).clone();
    let mut source = running.clone();
    let mut mapped = Vec::new();
    for &i in &order.replay {
        let replay = replay_one(git, before(i), &commits[i].commit, &running).map_err(SquashPartError::Join)?;
        match replay.result {
            ReplayResult::Clean(new) => running = new,
            ReplayResult::Conflicted { commit, files, .. } => {
                let request = commits[i].request.clone();
                return Ok(Err(SquashPartAnswer::ReorderConflicted { commit, request, files }));
            }
        }
        mapped.extend(replay.mapped);
        if Some(i) == order.last_taken {
            source = running.clone();
        }
    }
    let tree = |commit: &Oid| git.commit_info(commit).map(|info| info.tree).map_err(SquashError::Git);
    let (expected, found) = (tree(tip)?, tree(&running)?);
    if expected != found {
        return Ok(Err(SquashPartAnswer::ReorderMismatch { expected, found }));
    }
    Ok(Ok(Reorder { new_tip: running, mapped, source }))
}
