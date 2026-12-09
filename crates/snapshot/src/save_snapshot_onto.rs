//! save_snapshot_onto: everything a save does after its snapshot is in hand: choose and check the changed paths
//! against the save rule, build the tree to commit, build the message, commit that tree onto the commit the snapshot
//! was built on through hooked_save_commit, move the branch through the op log and set the folder's index. save and
//! save_from_snapshot both end here.
//! No unit test: it runs git and appends to the op log. Its own decisions are the tree to commit (snap's whole tree,
//! or named_tree) and named_tree's order of its two calls; they run git, so the swap cases
//! named_file_replaced_by_folder_matches_snapshot_shape and named_folder_replaced_by_file_matches_snapshot_shape in
//! tests/snapshot/save_rule_cases.rs cover them. Its other decisions are committed_paths, save_unchanged,
//! save_change_id, save_trailers, save_op, save_from_apply, saved_with_snapshot_from, refused_paths and saved_list
//! (through saved_paths), each with its tests. The integration cases are listed in save.rs and save_from_snapshot.rs;
//! the named-paths ones are in tests/snapshot/save_rule_cases.rs.

use crate::committed_paths::committed_paths;
use crate::empty_tree::empty_tree;
use crate::hooked_save_commit::hooked_save_commit;
use crate::refused_paths::refused_paths;
use crate::save_change_id::save_change_id;
use crate::save_from_apply::save_from_apply;
use crate::save_op::save_op;
use crate::save_trailers::save_trailers;
use crate::save_unchanged::save_unchanged;
use crate::saved_paths::saved_paths;
use crate::saved_with_snapshot_from::saved_with_snapshot_from;
use crate::{
    SaveError, SaveRule, SavedChange, SavedPath, SavedWithSnapshot, SnapshotError, SnapshotOutcome, SnapshotTarget,
};
use gitio::{Git, GitError, Oid};
use oplog::{apply, new_change_id, new_op_id, read_wuji_trailers, unix_now};
use std::path::PathBuf;

/// Saves `snap`'s tree, or with `rule.named` set only the named paths of it, as a commit on `head`'s branch with
/// `subject` and the Wuji trailers. `git` is rooted at the folder (`git.repo`). `head` is save_head's (branch, HEAD
/// as read now); `built_on` is the commit `snap` was taken on, and is the commit's parent, the source of the change
/// ID and the op's old value.
///
/// The paths whose entry differs between `snap`'s tree and `built_on`'s are listed (saved_paths); with `rule.named`
/// set, only those at or under a named path are kept (committed_paths), and every other path is neither checked nor
/// committed. Each kept path is checked against `rule` (refused_paths), and any refused path gives PathsRefused
/// before anything is written; with `rule.named` set, a kept path passes the `allowed` check, and the `refuse`
/// patterns only when named exactly, so a path under a named folder or `.` can still be refused. The tree to commit
/// is `snap`'s whole tree when `named` is empty, else `built_on`'s tree with each kept path taken from `snap`'s tree
/// (added, changed or removed). That tree equal to `built_on`'s with HEAD still at `built_on` writes no commit and
/// sets the folder's index to that tree, with an empty saved list. Otherwise the commit is written and the branch
/// moves from `built_on` through one op log entry, which refuses with BranchMoved when the branch is not at
/// `built_on`, and the index is set to the committed tree, files untouched; the outcome's saved list is the kept
/// paths.
///
/// The commit runs through hooked_save_commit on the written shape only, after the message (`subject` with the
/// Wuji trailers) is built, with the committed tree, `built_on` as the parent, that message and the trailer pairs.
/// Its HookRefused is returned as it is, with no branch moved, no save op logged and the index as it was. The
/// unchanged shape runs no hook. Errors are the Snapshot errors save names from after its snapshot step, then
/// PathsRefused and HookRefused.
pub(crate) fn save_snapshot_onto(
    git: &Git,
    target: &SnapshotTarget,
    subject: &str,
    head: (String, Oid),
    built_on: Oid,
    snap: SnapshotOutcome,
    rule: &SaveRule,
) -> Result<SavedWithSnapshot, SaveError> {
    let folder = &git.repo;
    let (branch, head_now) = head;
    let info = git.commit_info(&built_on).map_err(SnapshotError::Git)?;
    let saved = committed_paths(saved_paths(git, &info.tree, &snap.tree)?, &rule.named);
    // The check runs before the commit and the op that moves the branch, so a refused path is PathsRefused even when
    // the branch has also moved (where the op would give BranchMoved).
    let refused = refused_paths(rule, &saved);
    if !refused.is_empty() {
        return Err(SaveError::PathsRefused { paths: refused });
    }
    let tree = if rule.named.is_empty() {
        snap.tree.clone()
    } else {
        named_tree(git, &info.tree, &snap.tree, &saved).map_err(SnapshotError::Git)?
    };
    if let Some(index_tree) = save_unchanged(&tree, &info.tree, head_now != built_on) {
        git.set_index(folder, &index_tree)
            .map_err(|error| SnapshotError::IndexNotSet { commit: built_on.clone(), error })?;
        return Ok(saved_with_snapshot_from(snap, built_on, false, None, vec![]));
    }
    let trailers = read_wuji_trailers(git, &info.message).map_err(SnapshotError::Trailers)?;
    let change_id = match save_change_id(&built_on, &trailers, target)? {
        Some(id) => id,
        None => new_change_id().map_err(SnapshotError::ChangeId)?,
    };
    let pairs = save_trailers(&change_id, target);
    let message = git.with_trailers(subject, &pairs).map_err(SnapshotError::Git)?;
    let commit = hooked_save_commit(git, &tree, &built_on, message, &pairs)?;
    let common = git.common_dir().map_err(SnapshotError::Git)?;
    let op = save_op(&branch, &built_on, &commit, &target.actor, new_op_id(), unix_now());
    save_from_apply(apply(git, &common, &op).map_err(SnapshotError::Oplog)?)?;
    git.set_index(folder, &tree)
        .map_err(|error| SnapshotError::IndexNotSet { commit: commit.clone(), error })?;
    Ok(saved_with_snapshot_from(snap, commit, true, Some(change_id), saved))
}

/// `base` (the built-on tree) with each of `saved`'s paths taken from `snap_tree`: the Deleted ones removed first,
/// then the Added and Modified ones taken, each step skipped when it has no paths, so no paths gives `base`. Two
/// calls because tree_with_paths_answered refuses, in one call, a path and a path under it (a file and a folder
/// swapping places list `p` and `p/a`, one Deleted and one Added). A refusal or an unreadable answer is a GitError
/// with no args and no exit code carrying its text.
fn named_tree(git: &Git, base: &Oid, snap_tree: &Oid, saved: &[SavedPath]) -> Result<Oid, GitError> {
    let (deleted, taken): (Vec<&SavedPath>, Vec<&SavedPath>) =
        saved.iter().partition(|entry| entry.change == SavedChange::Deleted);
    let paths = |entries: Vec<&SavedPath>| entries.into_iter().map(|entry| entry.path.clone()).collect::<Vec<PathBuf>>();
    let mut tree = base.clone();
    if !deleted.is_empty() {
        tree = git.tree_with_paths_answered(&tree, &empty_tree(base)?, &paths(deleted))?;
    }
    if !taken.is_empty() {
        tree = git.tree_with_paths_answered(&tree, snap_tree, &paths(taken))?;
    }
    Ok(tree)
}
