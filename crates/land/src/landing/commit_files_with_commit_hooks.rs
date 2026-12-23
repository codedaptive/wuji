use crate::landing::{
    read_commit_files_start, record_integration_commit, CommitFilesAnswer, HookedCommitFilesCommitError,
};
use crate::squash::LandRefs;
use gitio::Git;
use snapshot::CommitPathsOutcome;
use std::path::PathBuf;
use wuji_api::FileSystem;

pub fn commit_files_with_commit_hooks(
    git: &Git,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    paths: &[PathBuf],
    message: &str,
    actor: &str,
) -> Result<CommitFilesAnswer, HookedCommitFilesCommitError> {
    let start = read_commit_files_start(git, refs)?;
    let commit = match snapshot::commit_paths(git, fs, &start.tip, paths, message)
        .map_err(HookedCommitFilesCommitError::from)?
    {
        CommitPathsOutcome::Same => return Ok(CommitFilesAnswer::Same),
        CommitPathsOutcome::Committed { commit, .. } => commit,
    };
    record_integration_commit(git, start, &commit, actor)?;
    Ok(CommitFilesAnswer::Committed { commit })
}
