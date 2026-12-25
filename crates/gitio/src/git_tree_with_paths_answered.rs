use crate::tree_with_paths_answer_from_vcs::tree_with_paths_answer_from_vcs;
use crate::Git;
use ccvcslib::{GitVcs, Revision, Vcs};
use std::path::PathBuf;
use wuji_types::{Oid, TreeWithPathsAnswerError, path_text};

pub(crate) fn git_tree_with_paths_answered(
    git: &Git,
    base: &Oid,
    from: &Oid,
    paths: &[PathBuf],
) -> Result<Oid, TreeWithPathsAnswerError> {
    let texts = paths
        .iter()
        .map(|path| path_text(path))
        .collect::<Result<Vec<_>, _>>()
        .map_err(TreeWithPathsAnswerError::Git)?;
    let (base, from) = (Revision(base.as_str().to_string()), Revision(from.as_str().to_string()));
    tree_with_paths_answer_from_vcs(GitVcs::default().tree_with_paths(&git.repo, &base, &from, &texts))
}
