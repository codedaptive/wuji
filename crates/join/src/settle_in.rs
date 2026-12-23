use wuji_api::GitObjects;
use crate::receipts::Receipts;
use crate::settled::Settled;
use crate::JoinError;
use wuji_types::{MergeTreeOutcome, Oid, TreeWithPathsAnswerError};
use std::path::PathBuf;

pub(crate) fn settle_in<G: ?Sized + GitObjects>(
    git: &G,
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
