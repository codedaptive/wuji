//! worktrees_from_siblings: ccvcslib's answer to question 38 (`sibling_working_copies`) as gitio's Worktrees.

use crate::oid_from_revision::oid_from_revision;
use ccvcslib::SiblingWorkingCopy;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, Worktree};

/// One Worktree per sibling, in order, path = root, head = revision, branch kept. ccvcslib's reader leaves a bare
/// entry (git's `bare` line) with neither revision nor branch, and every other entry has a revision, so `bare` is
/// "no revision and no branch"; `detached` is "no branch", so a bare entry is detached too. `prunable` is the root
/// gone from disk (`exists` says false). `admin_dir` is the `admin_dir` closure's answer for the root, judged like
/// `prunable` on the root as given. A revision that is not a full id is oid_from_revision's refusal.
pub(crate) fn worktrees_from_siblings(
    siblings: Vec<SiblingWorkingCopy>,
    exists: impl Fn(&Path) -> bool,
    admin_dir: impl Fn(&Path) -> Option<PathBuf>,
) -> Result<Vec<Worktree>, GitError> {
    siblings
        .into_iter()
        .map(|sibling| {
            let bare = sibling.revision.is_none() && sibling.branch.is_none();
            Ok(Worktree {
                head: sibling.revision.map(oid_from_revision).transpose()?,
                detached: sibling.branch.is_none(),
                bare,
                branch: sibling.branch,
                prunable: !exists(&sibling.root),
                admin_dir: admin_dir(&sibling.root),
                path: sibling.root,
            })
        })
        .collect()
}
