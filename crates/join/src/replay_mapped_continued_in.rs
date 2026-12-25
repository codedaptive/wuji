use wuji_api::{GitRepo, GitRefs, GitObjects, GitHistory};
use crate::remembering::Remembering;
use crate::replay_commits::replay_commits;
use wuji_types::{dropped_as_emptied, onto_found, JoinError, MappedCommit, MappedReplay, Oid, Receipts, Settled};

pub(crate) fn replay_mapped_continued_in<G: ?Sized + GitRepo + GitRefs + GitObjects + GitHistory>(
    git: &G,
    onto: &Oid,
    commit: &Oid,
    resolved: &Oid,
    replayed_tip: &Oid,
    remaining: &[Oid],
    receipts: &Receipts,
) -> Result<Settled<MappedReplay>, JoinError> {
    onto_found(git.rev_parse(onto.as_str())?, onto)?;
    let info = git.commit_info(commit)?;
    let parent = match info.parents.as_slice() {
        [parent] => parent,
        [] => return Err(JoinError::RootCommit(commit.clone())),
        _ => return Err(JoinError::MergeCommit(commit.clone())),
    };
    let resolved_tree = git.commit_info(resolved)?.tree;
    let start = if dropped_as_emptied(&resolved_tree, &git.commit_info(replayed_tip)?.tree, &info.tree, || {
        git.commit_info(parent).map(|info| info.tree)
    })? {
        replayed_tip
    } else {
        resolved
    };
    let Settled { answer, settled } = replay_commits(git, onto, start, remaining, Remembering::Off, receipts)?;
    let first = MappedCommit { source: commit.clone(), replayed: start.clone() };
    let mapped = std::iter::once(first).chain(answer.mapped).collect();
    Ok(Settled { answer: MappedReplay { result: answer.result, mapped }, settled })
}
