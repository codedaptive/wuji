use wuji_api::{GitFolder, GitHistory, GitObjects, GitRepo, LogOps};
use crate::committed_paths::committed_paths;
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
use wuji_types::{GitError, Oid};
use wuji_types::{pick_wuji_trailers, WujiTrailerError};
use std::path::PathBuf;

pub(crate) fn save_snapshot_onto<G, L>(
    git: &G,
    log: &L,
    target: &SnapshotTarget,
    subject: &str,
    head: (String, Oid),
    built_on: Oid,
    snap: SnapshotOutcome,
    rule: &SaveRule,
) -> Result<SavedWithSnapshot, SaveError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + ?Sized,
    L: LogOps + ?Sized,
{
    let folder = git.repo();
    let (branch, head_now) = head;
    let info = git.commit_info(&built_on).map_err(SnapshotError::Git)?;
    let saved = committed_paths(saved_paths(git, &info.tree, &snap.tree)?, &rule.named);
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
    let trailers = git.trailers(&info.message)
        .map_err(WujiTrailerError::Git)
        .and_then(|pairs| pick_wuji_trailers(&pairs).map_err(WujiTrailerError::ChangeId))
        .map_err(SnapshotError::Trailers)?;
    let change_id = match save_change_id(&built_on, &trailers, target)? {
        Some(id) => id,
        None => log.new_change_id().map_err(SnapshotError::ChangeId)?,
    };
    let pairs = save_trailers(&change_id, target);
    let message = git.with_trailers(subject, &pairs).map_err(SnapshotError::Git)?;
    let commit = hooked_save_commit(git, &tree, &built_on, message, &pairs)?;
    let op = save_op(&branch, &built_on, &commit, &target.actor, log.new_op_id(), log.unix_now());
    save_from_apply(log.apply(&op).map_err(SnapshotError::Oplog)?)?;
    git.set_index(folder, &tree)
        .map_err(|error| SnapshotError::IndexNotSet { commit: commit.clone(), error })?;
    Ok(saved_with_snapshot_from(snap, commit, true, Some(change_id), saved))
}

fn named_tree<G: GitObjects + ?Sized>(git: &G, base: &Oid, snap_tree: &Oid, saved: &[SavedPath]) -> Result<Oid, GitError> {
    let (deleted, taken): (Vec<&SavedPath>, Vec<&SavedPath>) =
        saved.iter().partition(|entry| entry.change == SavedChange::Deleted);
    let paths = |entries: Vec<&SavedPath>| entries.into_iter().map(|entry| entry.path.clone()).collect::<Vec<PathBuf>>();
    let mut tree = base.clone();
    if !deleted.is_empty() {
        tree = git.tree_with_paths_answered(&tree, &git.tree_of_files(&[])?, &paths(deleted))?;
    }
    if !taken.is_empty() {
        tree = git.tree_with_paths_answered(&tree, snap_tree, &paths(taken))?;
    }
    Ok(tree)
}
