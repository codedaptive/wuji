use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::count_empty::count_empty;
use crate::read_git_replay::read_git_replay;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use wuji_types::{onto_found, tip_found, JoinError, Oid, Receipts, ReplayResult, Settled};

pub(crate) fn replay_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ReplayResult>, JoinError> {
    onto_found(git.rev_parse(onto.as_str())?, onto)?;
    let tip_oid = tip_found(git.read_ref(tip)?, tip)?;
    if !range_has_merge(git, base, &tip_oid)? && git.replay_available()? {
        if let Some(new) = read_git_replay(GitHistory::replay(git, onto, onto, base, tip)?, tip)? {
            if count_empty(git, onto, &new)? <= count_empty(git, base, &tip_oid)? {
                return Ok(Settled { answer: ReplayResult::Clean(new), settled: Vec::new() });
            }
        }
    }
    let replayed = replay_fallback(git, base, &tip_oid, onto, Remembering::On(fs), receipts)?;
    Ok(Settled { answer: replayed.answer.result, settled: replayed.settled })
}

fn range_has_merge<G: ?Sized + GitObjects + GitHistory>(git: &G, base: &Oid, tip: &Oid) -> Result<bool, JoinError> {
    for commit in git.rev_list(base, tip)? {
        if git.commit_info(&commit)?.parents.len() > 1 {
            return Ok(true);
        }
    }
    Ok(false)
}
