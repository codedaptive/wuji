use crate::request_squash::{
    check_request_landing, read_request_own_commits, replay_request, request_squash_commit, request_taken_commits,
    SquashRequestAnswer, SquashRequestError,
};
use crate::squash::{record_squash, squash_bounds, LandRefs, SquashAnswer, SquashStep};
use crate::squash_part::read_zone_commits;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, JoinOps, LogOps};
use wuji_types::{Oid, Receipts, Settled};

#[allow(clippy::too_many_arguments)]
pub fn squash_request_with_commit_hooks<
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
    request: &str,
    request_ref: &str,
    base: Option<&Oid>,
    actor: &str,
    message: Option<&str>,
    receipts: &Receipts,
) -> Result<Settled<SquashRequestAnswer>, SquashRequestError> {
    let refusal = |answer| Ok(Settled { answer, settled: Vec::new() });
    let (origin, tip, zone_base) = squash_bounds(git, refs, zone)?;
    let nothing = || SquashRequestAnswer::Squashed(SquashAnswer::Nothing { source: origin.clone() });
    let prior = match check_request_landing(git, fs, zone, request, &origin)? {
        Ok(prior) => prior,
        Err(answer) => return refusal(answer),
    };
    let zone_commits = read_zone_commits(git, &zone_base, &tip)?;
    let own = read_request_own_commits(git, join, &tip, &origin, request_ref, base)?;
    let taken = match request_taken_commits(&zone_commits, request, &own) {
        Ok(taken) => taken,
        Err(commit) => return refusal(SquashRequestAnswer::MergeInRequest { commit }),
    };
    let Some(source) = taken.last() else { return refusal(nothing()) };
    let Settled { answer: running, settled } = match replay_request(git, join, &taken, &origin, receipts)? {
        Ok(replayed) => replayed,
        Err(conflicted) => return Ok(conflicted),
    };
    if running == origin {
        return Ok(Settled { answer: nothing(), settled });
    }
    let step =
        request_squash_commit(git, log, (zone, request), (&origin, &running), &taken, source, prior, message)?;
    let answer = match step {
        SquashStep::Answered(answer) => answer,
        SquashStep::New(new) => record_squash(log, "land-squash-request", new, actor)?,
    };
    Ok(Settled { answer: SquashRequestAnswer::Squashed(answer), settled })
}
