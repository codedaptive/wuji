//! reorder_zone: a zone's commits replayed one by one into the order decide_order chose, their receipt paths settled
//! to the running tip, moving no ref.
//! No unit test: it runs git and join; decide_order_tests covers the order. Covered by
//! tests/squash_part_zit/reorder_cases.rs through squash_part_with_commit_hooks_settling, and its receipts by
//! squash_part_reorders_with_settled_receipts through squash_part_with_commit_hooks_settling.

use crate::squash::{extend_settled, SquashError};
use crate::squash_part::{Reorder, SquashPartAnswer, SquashPartError, ZoneCommit, ZoneOrder};
use gitio::{Git, Oid};
use join::{replay_mapped_by_id_settling, Receipts, ReplayResult, Settled};

/// Replays `order.replay` in turn, each commit alone from its parent onto the running tip, which starts at Ck
/// (`commits[kept - 1]`, or `base` when `kept` is 0), each conflicted path `receipts` matches settled to the running
/// tip (replay_mapped_by_id_settling). A commit's parent is the one before it in `commits`, or `base` for the first:
/// the zone holds no merge, so base..tip is one parent chain. A clean replay moves the running tip and adds its
/// mapped commits; a conflict is Err(ReorderConflicted) naming the commit, its request and the files left. The new
/// tip's tree must be `tip`'s, or differ from it only at settled paths, else Err(ReorderMismatch) with both trees.
/// Each Err comes with the paths settled so far. `source` is the running tip after the last taken commit: its
/// replay, or the tip before it when it was dropped as emptied. A git failure is SquashError::Git, as Squash; a
/// replay that fails is Join.
pub(crate) fn reorder_zone(
    git: &Git,
    commits: &[ZoneCommit],
    order: &ZoneOrder,
    base: &Oid,
    tip: &Oid,
    receipts: &Receipts,
) -> Result<Result<Reorder, Settled<SquashPartAnswer>>, SquashPartError> {
    let before = |i: usize| i.checked_sub(1).map_or(base, |p| &commits[p].commit);
    let mut running = before(order.kept).clone();
    let mut source = running.clone();
    let mut mapped = Vec::new();
    let mut settled = Vec::new();
    for &i in &order.replay {
        let Settled { answer: replay, settled: more } =
            replay_mapped_by_id_settling(git, before(i), &commits[i].commit, &running, receipts)
                .map_err(SquashPartError::Join)?;
        extend_settled(&mut settled, more);
        match replay.result {
            ReplayResult::Clean(new) => running = new,
            ReplayResult::Conflicted { commit, files, .. } => {
                let request = commits[i].request.clone();
                let answer = SquashPartAnswer::ReorderConflicted { commit, request, files };
                return Ok(Err(Settled { answer, settled }));
            }
        }
        mapped.extend(replay.mapped);
        if Some(i) == order.last_taken {
            source = running.clone();
        }
    }
    let tree = |commit: &Oid| git.commit_info(commit).map(|info| info.tree).map_err(SquashError::Git);
    let (expected, found) = (tree(tip)?, tree(&running)?);
    if expected != found
        && !git.changed_files(tip, &running).map_err(SquashError::Git)?.iter().all(|path| settled.contains(path))
    {
        return Ok(Err(Settled { answer: SquashPartAnswer::ReorderMismatch { expected, found }, settled }));
    }
    Ok(Ok(Reorder { new_tip: running, mapped, source, settled }))
}
