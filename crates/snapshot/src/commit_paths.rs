use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};
use crate::named_path_excludes::named_path_excludes;
use crate::outside_path::outside_path;
use crate::set_index_paths::set_index_paths;
use crate::symlinked_ancestor::symlinked_ancestor;
use crate::{CommitPathsError, CommitPathsFailure, CommitPathsOutcome};
use wuji_types::{path_text, GitError, HookedCommitOutcome, Oid, TreeEntryError, TreeWithPathsAnswerError};
use std::path::{Path, PathBuf};

pub fn commit_paths<G>(
    git: &G,
    fs: &dyn FileSystem,
    parent: &Oid,
    paths: &[PathBuf],
    message: &str,
) -> Result<CommitPathsOutcome, CommitPathsFailure>
where
    G: GitRepo + GitFolder + GitObjects + ?Sized,
{
    check_paths(fs, git.repo(), paths)?;
    let git_paths: Vec<PathBuf> =
        paths.iter().map(|path| path_text(path).ok().map_or_else(|| path.clone(), PathBuf::from)).collect();
    let parent_tree = git.commit_info(parent).map_err(CommitPathsError::Git)?.tree;
    let from = git
        .snapshot_tree_excluding(parent, &named_path_excludes(fs, git.repo(), paths))
        .map_err(CommitPathsError::Git)?;
    let tree = git.tree_with_paths_answered(&parent_tree, &from, &git_paths).map_err(tree_answer_error)?;
    for (path, git_path) in paths.iter().zip(&git_paths) {
        refuse_not_added(git, fs, &from, path, git_path)?;
    }
    if tree == parent_tree {
        return Ok(CommitPathsOutcome::Same);
    }
    let commit = commit_hooked(git, &tree, parent, message)?;
    set_index_paths(git, &tree, &git_paths)
        .map_err(|error| CommitPathsError::IndexNotSet { commit: commit.clone(), error })?;
    Ok(CommitPathsOutcome::Committed { commit, tree })
}

fn tree_answer_error(error: TreeWithPathsAnswerError) -> CommitPathsError {
    match error {
        TreeWithPathsAnswerError::Refused(refusal) => CommitPathsError::Paths(refusal),
        TreeWithPathsAnswerError::Unreadable { message } => {
            CommitPathsError::Git(GitError::refusal(Vec::new(), message))
        }
        TreeWithPathsAnswerError::Git(error) => CommitPathsError::Git(error),
    }
}

fn commit_hooked<G: GitFolder + ?Sized>(git: &G, tree: &Oid, parent: &Oid, message: &str) -> Result<Oid, CommitPathsFailure> {
    match git
        .commit_with_hooks(tree, std::slice::from_ref(parent), message, None, None)
        .map_err(CommitPathsError::Git)?
    {
        HookedCommitOutcome::Committed { commit, .. } => Ok(commit),
        HookedCommitOutcome::Refused(refusal) => Err(CommitPathsFailure::HookRefused(refusal)),
    }
}

fn check_paths(fs: &dyn FileSystem, folder: &Path, paths: &[PathBuf]) -> Result<(), CommitPathsFailure> {
    for path in paths {
        if let Some(refusal) = outside_path(path) {
            return Err(refusal.into());
        }
        symlinked_ancestor(fs, folder, path)?;
    }
    Ok(())
}

fn refuse_not_added<G: GitRepo + GitObjects + ?Sized>(
    git: &G,
    fs: &dyn FileSystem,
    from: &Oid,
    path: &Path,
    git_path: &Path,
) -> Result<(), CommitPathsError> {
    if !matches!(fs.entry(&git.repo().join(path)), Ok(Some(_))) {
        return Ok(());
    }
    match git.tree_entry_typed(from, git_path) {
        Ok(Some(_)) | Err(TreeEntryError::NotABlob { .. }) => Ok(()),
        Ok(None) => Err(CommitPathsError::NotAdded { path: path.to_path_buf() }),
        Err(TreeEntryError::Git(error)) => Err(CommitPathsError::Git(error)),
    }
}
