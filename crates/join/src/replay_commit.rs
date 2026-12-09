//! replay_commit: replay one commit onto the running tip.

use crate::fill_remembered::fill_remembered;
use crate::receipts::Receipts;
use crate::remembering::Remembering;
use crate::replay_git::ReplayGit;
use crate::settle_in::settle_in;
use crate::settled::Settled;
use crate::step::Step;
use crate::JoinError;
use gitio::{MergeTreeOutcome, Oid};

/// Merges `commit` onto `running_tip` from the commit's one parent, reading merge attributes from `onto`, then settles
/// the conflicted paths `receipts` matches to `running_tip`'s side (settle_in, ours being `running_tip`) before any
/// remembered resolution is read. Clean: writes a commit of the merged tree on `running_tip` with the original message
/// (trailers and change ID kept) and author (its raw date unchanged); the committer is left to git's own identity, as
/// git replay does. A commit that becomes empty is dropped: when the merged tree equals the running tip's tree and the
/// commit changed its parent's tree, no commit is written. A commit already empty at its source (its tree equals its
/// parent's) is kept. git's replay is used only when its answer keeps no commit it made empty, so both replay paths
/// give one answer. A merge whose conflicted paths all settle goes on as a clean merge with the settled tree.
/// Conflicted with `remembering` Off: the tree and the paths left, and no commit is written. With it On, the paths left
/// are first filled from the remembered-resolutions store (fill_remembered): when none is left, the filled tree goes
/// on as a clean merge's tree (the emptied-commit rule, then the commit); otherwise Conflicted with the filled tree and
/// the paths left. Every answer carries the paths settled. A root or merge commit is refused before any merge, and so
/// is a commit whose author date is empty, since commit_tree cannot hand an empty date back unchanged.
pub(crate) fn replay_commit(
    git: &impl ReplayGit,
    onto: &Oid,
    running_tip: &Oid,
    commit: &Oid,
    remembering: Remembering,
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
    let tree = match answer {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { tree, files } if remembering == Remembering::Off => {
            return Ok(Settled { answer: Step::Conflicted { tree, files }, settled })
        }
        MergeTreeOutcome::Conflicted { tree, files } => {
            match fill_remembered(git, parent, running_tip, commit, &tree, files)? {
                (filled, rest) if rest.is_empty() => filled,
                (tree, files) => return Ok(Settled { answer: Step::Conflicted { tree, files }, settled }),
            }
        }
    };
    if git.commit_info(running_tip)?.tree == tree && git.commit_info(parent)?.tree != info.tree {
        return Ok(Settled { answer: Step::Dropped, settled });
    }
    let new = git.commit_tree(&tree, std::slice::from_ref(running_tip), &info.message, Some(&info.author), None)?;
    Ok(Settled { answer: Step::Clean(new), settled })
}
