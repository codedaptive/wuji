use wuji_api::{GitObjects, GitHistory};
use super::{folded_tree, mismatch_answer, AbsorbAnswer, HomedHunk, PathText};
use crate::JoinRunError;
use wuji_types::Oid;

pub(crate) fn absorb_check<G: ?Sized + GitObjects + GitHistory>(
    git: &G,
    t: &Oid,
    tip: &Oid,
    texts: &[PathText],
    hunks: &[&HomedHunk],
) -> Result<Option<AbsorbAnswer>, JoinRunError> {
    let expected = folded_tree(git, t, texts, hunks)?;
    let actual = git.commit_info(tip).map_err(JoinRunError::Git)?.tree;
    if expected == actual {
        return Ok(mismatch_answer(&expected, &actual, &[]));
    }
    let commit =
        git.commit_tree(&expected, std::slice::from_ref(t), "absorb check", None, None).map_err(JoinRunError::Git)?;
    let differing = git.changed_files(&commit, tip).map_err(JoinRunError::Git)?;
    Ok(mismatch_answer(&expected, &actual, &differing))
}
