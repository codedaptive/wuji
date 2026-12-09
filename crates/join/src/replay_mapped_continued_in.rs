//! replay_mapped_continued_in: replay_mapped_continued_settling's decisions, over any ReplayGit, so they can be
//! unit-tested with a fake.

use crate::check_onto::check_onto;
use crate::dropped_as_emptied::dropped_as_emptied;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use crate::replay_git::ReplayGit;
use crate::settled::Settled;
use crate::{JoinError, MappedCommit, MappedReplay};
use gitio::Oid;

/// Checks `onto` exists before any other call, then reads `commit` (a root or merge commit is refused, as
/// replay_commit refuses it) and `resolved`'s tree. The replay goes on from `resolved`, or from `replayed_tip` when
/// dropped_as_emptied drops `resolved`, and replays `remaining` onto it with replay_commits, reading no remembered
/// resolution (Remembering::Off). The answer is that replay's result and settled paths, with `commit` mapped to the
/// tip the replay went on from ahead of the replay's mapping. Writes objects; moves no ref.
// Each argument is a plain field of the paused replay; a struct would be a new public type for one call.
#[allow(clippy::too_many_arguments)]
pub(crate) fn replay_mapped_continued_in(
    git: &impl ReplayGit,
    onto: &Oid,
    commit: &Oid,
    resolved: &Oid,
    replayed_tip: &Oid,
    remaining: &[Oid],
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    check_onto(git, onto)?;
    let info = git.commit_info(commit)?;
    let parent = match info.parents.as_slice() {
        [parent] => parent,
        [] => return Err(JoinError::RootCommit(commit.clone())),
        _ => return Err(JoinError::MergeCommit(commit.clone())),
    };
    let resolved_tree = git.commit_info(resolved)?.tree;
    let start = if dropped_as_emptied(git, replayed_tip, &resolved_tree, parent, &info.tree)? {
        replayed_tip
    } else {
        resolved
    };
    let Settled { answer, settled } = replay_commits(git, onto, start, remaining, Remembering::Off, receipts)?;
    let first = MappedCommit { source: commit.clone(), replayed: start.clone() };
    let mapped = std::iter::once(first).chain(answer.mapped).collect();
    Ok(Settled { answer: MappedReplay { result: answer.result, mapped }, settled })
}
