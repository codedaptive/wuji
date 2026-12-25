use crate::oid_from_revision::oid_from_revision;
use ccvcslib::MergeOutcome;
use std::path::PathBuf;
use wuji_types::{GitError, MergeTreeOutcome};

pub(crate) fn merge_tree_outcome_from_merge(
    args: Vec<String>,
    outcome: MergeOutcome,
) -> Result<MergeTreeOutcome, GitError> {
    match outcome {
        MergeOutcome::Clean { tree } => Ok(MergeTreeOutcome::Clean(oid_from_revision(tree)?)),
        MergeOutcome::Conflicted { paths, .. } if paths.is_empty() => Err(GitError {
            args,
            code: Some(1),
            stderr: "git reported a merge conflict but named no conflicted path".to_string(),
        }),
        MergeOutcome::Conflicted { tree, paths } => Ok(MergeTreeOutcome::Conflicted {
            tree: oid_from_revision(tree)?,
            files: paths.into_iter().map(PathBuf::from).collect(),
        }),
    }
}
