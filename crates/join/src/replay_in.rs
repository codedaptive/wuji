use wuji_api::{FileSystem, GitRepo, GitRefs, GitObjects, GitHistory};
use crate::check_onto::check_onto;
use crate::count_empty::count_empty;
use crate::read_git_replay::read_git_replay;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::settled::Settled;
use crate::{JoinError, ReplayResult};
use wuji_types::Oid;

pub(crate) fn replay_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    fs: &dyn FileSystem,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ReplayResult>, JoinError> {
    check_onto(git, onto)?;
    let tip_oid = git.read_ref(tip)?.ok_or_else(|| JoinError::TipMissing(tip.to_string()))?;
    if git.replay_available()? {
        if let Some(new) = read_git_replay(GitHistory::replay(git, onto, onto, base, tip)?, tip)? {
            if count_empty(git, onto, &new)? <= count_empty(git, base, &tip_oid)? {
                return Ok(Settled { answer: ReplayResult::Clean(new), settled: Vec::new() });
            }
        }
    }
    let replayed = replay_fallback(git, base, &tip_oid, onto, Remembering::On(fs), receipts)?;
    Ok(Settled { answer: replayed.answer.result, settled: replayed.settled })
}
