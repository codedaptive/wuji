use crate::landing::{
    read_commit_files_start, record_integration_commit, CommitFilesAnswer, HookedCommitFilesCommitError,
};
use crate::squash::LandRefs;
use std::path::PathBuf;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo, LogOps, SnapshotOps};
use wuji_types::CommitPathsOutcome;

#[allow(clippy::too_many_arguments)]
pub fn commit_files_with_commit_hooks<
    G: ?Sized + GitRepo + GitRefs + GitFolder,
    L: ?Sized + LogOps,
    S: ?Sized + SnapshotOps,
>(
    git: &G,
    log: &L,
    snapshot: &S,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    paths: &[PathBuf],
    message: &str,
    actor: &str,
) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
    let start = read_commit_files_start(git, fs, refs)?;
    let commit = match snapshot.commit_paths(&start.tip, paths, message).map_err(HookedCommitFilesCommitError::from)? {
        CommitPathsOutcome::Same => return Ok(CommitFilesAnswer::Same),
        CommitPathsOutcome::Committed { commit, .. } => commit,
    };
    record_integration_commit(log, fs, start, &commit, actor)?;
    Ok(CommitFilesAnswer::Committed { commit })
}
