use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::{GitError, IndexTreeError, Oid, TreeWithPathsAnswerError};
use std::path::PathBuf;

pub(crate) fn set_index_paths<G>(
    git: &G,
    tree: &Oid,
    paths: &[PathBuf],
) -> Result<(), IndexTreeError>
where
    G: GitRepo + GitFolder + GitObjects + ?Sized,
{
    let index = git.index_tree(git.repo())?;
    let merged = git.tree_with_paths_answered(&index, tree, paths).map_err(|error| {
        IndexTreeError::Git(match error {
            TreeWithPathsAnswerError::Refused(refusal) => GitError::refusal(Vec::new(), refusal.to_string()),
            TreeWithPathsAnswerError::Unreadable { message } => GitError::refusal(Vec::new(), message),
            TreeWithPathsAnswerError::Git(error) => error,
        })
    })?;
    git.set_index(git.repo(), &merged).map_err(IndexTreeError::Git)
}
