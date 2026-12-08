//! absorb_check: whether a rewritten tip is T with every folded hunk applied. No unit test: it runs git; its decision
//! is mismatch_answer (mismatch_answer_tests), and the absorb ZITs in crates/join/tests/absorb/main.rs cover the
//! check passing (every Absorbed answer).

use super::{folded_tree, mismatch_answer, AbsorbAnswer, HomedHunk, PathText};
use crate::JoinRunError;
use gitio::{Git, Oid};

/// mismatch_answer of folded_tree(`t`, every one of `hunks`) and `tip`'s tree: None when they are equal, else
/// Mismatch. Only when they differ are the paths read: a commit of the expected tree is written on `t` (message
/// `absorb check`, git's own author) so changed_files can compare it with `tip`. Writes objects only; no ref moves.
pub(crate) fn absorb_check(
    git: &Git,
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
