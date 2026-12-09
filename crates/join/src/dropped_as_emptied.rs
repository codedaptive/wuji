//! dropped_as_emptied: the emptied-commit rule every commit-by-commit replay applies before it writes a commit.

use crate::replay_git::ReplayGit;
use gitio::{GitError, Oid};

/// True when a replayed commit becomes empty and is dropped: its merged `tree` equals `running_tip`'s tree and the
/// source commit changed its `parent`'s tree (`source_tree` differs from it). A commit already empty at its source
/// (its tree equals its parent's) is kept, so false. The parent is read only when the merged tree equals the running
/// tip's.
pub(crate) fn dropped_as_emptied(
    git: &impl ReplayGit,
    running_tip: &Oid,
    tree: &Oid,
    parent: &Oid,
    source_tree: &Oid,
) -> Result<bool, GitError> {
    Ok(git.commit_info(running_tip)?.tree == *tree && git.commit_info(parent)?.tree != *source_tree)
}
