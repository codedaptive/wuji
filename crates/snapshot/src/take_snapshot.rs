use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use crate::decide_snapshot::decide_snapshot;
use crate::folder_tree::folder_tree;
use crate::read_previous_snapshot::read_previous_snapshot;
use crate::snapshot_decision::SnapshotDecision;
use crate::snapshot_from_apply::snapshot_from_apply;
use crate::snapshot_op::snapshot_op;
use crate::snapshot_parents::snapshot_parents;
use crate::snapshot_trailers::snapshot_trailers;
use crate::target_actor::target_actor;
use wuji_types::{FormatterRun, SnapshotError, SnapshotOutcome, SnapshotTarget};

pub(crate) fn take_snapshot<G, L>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
    refname: String,
    formatted: Option<FormatterRun>,
) -> Result<SnapshotOutcome, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
    L: LogOps + ?Sized,
{
    let (head, tree, refused) = folder_tree(git, fs, extra_folders, size_cap)?;
    let previous = read_previous_snapshot(git, &refname)?;
    if let SnapshotDecision::Unchanged(commit) = decide_snapshot(&tree, previous.as_ref()) {
        return Ok(SnapshotOutcome { commit, tree, written: false, refused, formatted });
    }
    let previous_commit = previous.as_ref().map(|p| &p.commit);
    let message = git
        .with_trailers("snapshot\n", &snapshot_trailers(target))
        .map_err(SnapshotError::Git)?;
    let commit = git
        .commit_tree(&tree, &snapshot_parents(&head, previous_commit), &message, None, None)
        .map_err(SnapshotError::Git)?;
    let op = snapshot_op(&refname, previous_commit, &commit, target_actor(target), log.new_op_id(), log.unix_now());
    snapshot_from_apply(log.apply(&op).map_err(SnapshotError::Oplog)?, commit, tree, refused, formatted)
}
