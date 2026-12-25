use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use ccvcslib::{Revision, TreeWithPathsOutcome, VcsError};
use wuji_types::GitError;

pub(crate) fn peeled_tree(answer: Result<TreeWithPathsOutcome, VcsError>) -> Result<Revision, GitError> {
    match answer {
        Ok(TreeWithPathsOutcome::Tree(tree)) => Ok(tree),
        Ok(TreeWithPathsOutcome::Refused(refusal)) => {
            Err(GitError::refusal(Vec::new(), format!("tree_with_paths refused with no paths: {refusal:?}")))
        }
        Err(error) => Err(git_error_from_vcs_error(error)),
    }
}
