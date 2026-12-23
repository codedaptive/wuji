use wuji_api::{GitRepo, GitObjects, GitHistory};
use crate::dropped_as_emptied::dropped_as_emptied;
use crate::fill_remembered::fill_remembered;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::step::Step;
use crate::JoinError;
use wuji_types::{MergeTreeOutcome, Oid};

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
        _ => return Err(JoinError::MergeCommit(commit.clone())),
    };
    if info.author.date.as_deref() == Some("") {
        return Err(JoinError::EmptyAuthorDate(commit.clone()));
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
    if dropped_as_emptied(git, running_tip, &tree, parent, &info.tree)? {
        return Ok(Settled { answer: Step::Dropped, settled });
    }
    let new = git.commit_tree(&tree, std::slice::from_ref(running_tip), &info.message, Some(&info.author), None)?;
    Ok(Settled { answer: Step::Clean(new), settled })
}
