use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::check_onto::check_onto;
use crate::dropped_as_emptied::dropped_as_emptied;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use crate::settled::Settled;
use crate::{JoinError, MappedCommit, MappedReplay};
use wuji_types::Oid;

pub(crate) fn replay_mapped_continued_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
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
