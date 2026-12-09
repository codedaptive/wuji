//! settle_in: one merge's conflicted receipt paths taken from the onto side, over any ReplayGit, so it can be
//! unit-tested with a fake (settle_in_tests).

use crate::receipts::Receipts;
use crate::replay_git::ReplayGit;
use crate::settled::Settled;
use crate::JoinError;
use gitio::{MergeTreeOutcome, Oid, TreeWithPathsAnswerError};
use std::path::PathBuf;

/// `outcome` (a merge whose ours is `onto`) with each conflicted path `receipts` matches taken from `onto`'s tree:
/// onto's entry, or none where onto has none (tree_with_paths_answered). A clean outcome, or a conflicted one with no
/// matched path, comes back unchanged with nothing settled and no git call. Otherwise all matched paths, in git's
/// order, are settled in one tree_with_paths_answered call: none left is Clean with the settled tree, else
/// Conflicted with the settled tree and only the paths left. A rename/rename needs nothing apart: each path git lists
/// for it is settled when matched. A refused or unreadable answer (for example onto holding a folder at a matched
/// path) settles nothing: the outcome comes back unchanged, its paths still conflicted, so remembered resolutions may
/// then answer them as any conflicted path. A git failure is Git.
pub(crate) fn settle_in(
    git: &impl ReplayGit,
    onto: &Oid,
    outcome: MergeTreeOutcome,
    receipts: &Receipts,
) -> Result<Settled<MergeTreeOutcome>, JoinError> {
    let MergeTreeOutcome::Conflicted { tree, files } = &outcome else {
        return Ok(Settled { answer: outcome, settled: Vec::new() });
    };
    let matched: Vec<PathBuf> = files.iter().filter(|path| (receipts.0)(path)).cloned().collect();
    if matched.is_empty() {
        return Ok(Settled { answer: outcome, settled: Vec::new() });
    }
    let onto_tree = git.commit_info(onto)?.tree;
    let settled_tree = match git.tree_with_paths_answered(tree, &onto_tree, &matched) {
        Ok(settled_tree) => settled_tree,
        Err(TreeWithPathsAnswerError::Git(error)) => return Err(JoinError::Git(error)),
        Err(TreeWithPathsAnswerError::Refused(_) | TreeWithPathsAnswerError::Unreadable { .. }) => {
            return Ok(Settled { answer: outcome, settled: Vec::new() })
        }
    };
    let rest: Vec<PathBuf> = files.iter().filter(|path| !matched.contains(path)).cloned().collect();
    let answer = if rest.is_empty() {
        MergeTreeOutcome::Clean(settled_tree)
    } else {
        MergeTreeOutcome::Conflicted { tree: settled_tree, files: rest }
    };
    Ok(Settled { answer, settled: matched })
}
