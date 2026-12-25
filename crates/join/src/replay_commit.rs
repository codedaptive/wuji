use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::fill_remembered::fill_remembered;
use crate::remembering::Remembering;
use crate::settle_in::settle_in;
use crate::step::Step;
use wuji_types::{dropped_as_emptied, JoinError, MergeTreeOutcome, Oid, Receipts, Settled};

pub(crate) fn replay_commit<G: ?Sized + GitRepo + GitObjects + GitHistory>(
    git: &G,
    onto: &Oid,
    running_tip: &Oid,
    commit: &Oid,
    remembering: Remembering<'_>,
    receipts: &Receipts,
) -> Result<Settled<Step>, JoinError> {
    let info = git.commit_info(commit)?;
    let parent = match info.parents.as_slice() {
        [parent] => parent,
        [] => return Err(JoinError::RootCommit(commit.clone())),
        [first, ..] if git.commit_info(first)?.tree == info.tree => first,
        _ => return Err(JoinError::MergeCommit(commit.clone())),
    };
    if info.author.date.as_deref() == Some("") {
        return Err(JoinError::EmptyAuthorDate(commit.clone()));
    }
    if info.parents.len() > 1 {
        let mut parents = info.parents.clone();
        parents[0] = running_tip.clone();
        let new = git.commit_tree(&git.commit_info(running_tip)?.tree, &parents, &info.message, Some(&info.author), None)?;
        return Ok(Settled { answer: Step::Clean(new), settled: Vec::new() });
    }
    let merged = git.merge_tree(onto, Some(parent), running_tip, commit)?;
    let Settled { answer, settled } = settle_in(git, running_tip, merged, receipts)?;
    let tree = match (answer, remembering) {
        (MergeTreeOutcome::Clean(tree), _) => tree,
        (MergeTreeOutcome::Conflicted { tree, files }, Remembering::Off) => {
            return Ok(Settled { answer: Step::Conflicted { tree, files }, settled })
        }
        (MergeTreeOutcome::Conflicted { tree, files }, Remembering::On(fs)) => {
            match fill_remembered(git, fs, parent, running_tip, commit, &tree, files)? {
                (filled, rest) if rest.is_empty() => filled,
                (tree, files) => return Ok(Settled { answer: Step::Conflicted { tree, files }, settled }),
            }
        }
    };
    if dropped_as_emptied(&tree, &git.commit_info(running_tip)?.tree, &info.tree, || {
        git.commit_info(parent).map(|info| info.tree)
    })? {
        return Ok(Settled { answer: Step::Dropped, settled });
    }
    let new = git.commit_tree(&tree, std::slice::from_ref(running_tip), &info.message, Some(&info.author), None)?;
    Ok(Settled { answer: Step::Clean(new), settled })
}
