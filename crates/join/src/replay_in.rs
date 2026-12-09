//! replay_in: replay's decisions, over any ReplayGit, so they can be unit-tested with a fake.

use crate::check_onto::check_onto;
use crate::count_empty::count_empty;
use crate::read_git_replay::read_git_replay;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_fallback::replay_fallback;
use crate::replay_git::ReplayGit;
use crate::settled::Settled;
use crate::{JoinError, ReplayResult};
use gitio::Oid;

/// Checks `onto` exists before any other call, then reads the full ref `tip` (TipMissing when absent). With git's
/// replay available it runs it; an answer holding the tip's update is the new tip, unless `onto..new` holds more empty
/// commits than `base..tip` (some gits' replay, such as 2.46.0, keep a commit the replay made empty, which join drops).
/// That answer, a conflicted answer, or one with no updates (git can replay and print nothing), is replayed again
/// commit by commit, whose answer names the commit, tree and files git's replay does not. Without git's replay, the
/// commit-by-commit replay is the answer. The commit-by-commit replay reads the remembered-resolutions store
/// (Remembering::On), so a conflicted path resolved before is filled and only the rest conflict; before that it
/// settles the conflicted paths `receipts` matches to the running tip's side (replay_commit). The answer lists the
/// paths settled: none when git's replay is the answer, since a clean replay has no conflicted path to settle.
pub(crate) fn replay_in(
    git: &impl ReplayGit,
    base: &Oid,
    tip: &str,
    onto: &Oid,
    receipts: &Receipts,
) -> Result<Settled<ReplayResult>, JoinError> {
    check_onto(git, onto)?;
    let tip_oid = git.read_ref(tip)?.ok_or_else(|| JoinError::TipMissing(tip.to_string()))?;
    if git.replay_available()? {
        if let Some(new) = read_git_replay(git.replay(onto, base, tip)?, tip)? {
            if count_empty(git, onto, &new)? <= count_empty(git, base, &tip_oid)? {
                return Ok(Settled { answer: ReplayResult::Clean(new), settled: Vec::new() });
            }
        }
    }
    let replayed = replay_fallback(git, base, &tip_oid, onto, Remembering::On, receipts)?;
    Ok(Settled { answer: replayed.answer.result, settled: replayed.settled })
}
