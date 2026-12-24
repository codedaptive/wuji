use crate::squash::{squash_bounds, LandRefs};
use crate::squash_part::{
    check_squash_out, decide_order, read_zone_commits, squash_in_place, squash_reordered, taken_commits, SquashPart,
    SquashPartAnswer, SquashPartError,
};
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub fn squash_part_with_commit_hooks_settling<
    G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory + GitFolder,
    L: ?Sized + LogOps,
    J: ?Sized + JoinOps,
>(
    git: &G,
    log: &L,
    join: &J,
    fs: &dyn FileSystem,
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
    let held = match check_squash_out(git, fs, zone, part, origin, tip)? {
        Ok(held) => held,
        Err(answer) => return refusal(answer),
    };
    let order = match taken_commits(&commits, part, held.as_ref()) {
        Ok(taken) => decide_order(&taken),
        Err(request) => return refusal(SquashPartAnswer::NotJoined { request }),
    };
    if !order.replay.is_empty() {
        return squash_reordered(git, log, join, zone, &bounds, &commits, &order, (actor, message), receipts);
    }
    let source = order.last_taken.map_or_else(|| base.clone(), |i| commits[i].commit.clone());
    let Settled { answer, settled } = squash_in_place(git, log, join, zone, origin, source, actor, message, receipts)?;
    Ok(Settled { answer: SquashPartAnswer::Squashed(answer), settled })
}
