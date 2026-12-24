use crate::squash::{extend_settled, SquashError};
use crate::squash_part::{Reorder, SquashPartAnswer, SquashPartError, ZoneCommit, ZoneOrder};
use wuji_api::{GitHistory, GitObjects, JoinOps};
use wuji_types::{Oid, Receipts, ReplayResult, Settled};

pub(crate) fn reorder_zone<G: ?Sized + GitObjects + GitHistory, J: ?Sized + JoinOps>(
    git: &G,
    join: &J,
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
        let Settled { answer: replay, settled: more } = join
            .replay_mapped_by_id(before(i), &commits[i].commit, &running, receipts)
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
