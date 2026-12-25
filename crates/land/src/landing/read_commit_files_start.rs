use crate::landing::{decide_commit_files, read_landing_state, CommitFilesStart};
use crate::squash::read_tip;
use wuji_api::{FileSystem, GitFolder, GitRefs, GitRepo};
use wuji_types::{CommitFilesError, LandError, LandRefs};

pub(crate) fn read_commit_files_start<G: ?Sized + GitRepo + GitRefs + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
    refs: &LandRefs,
) -> Result<CommitFilesStart, CommitFilesError> {
    let integration_ref = format!("refs/heads/{}", refs.integration_branch);
    let tip = read_tip(git, &integration_ref).map_err(LandError::Squash).map_err(CommitFilesError::Land)?;
    let common = git.common_dir().map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let state = read_landing_state(fs, &common).map_err(LandError::State).map_err(CommitFilesError::Land)?;
    let (_, folder) = git.head(git.repo()).map_err(LandError::Git).map_err(CommitFilesError::Land)?;
    let resolved = decide_commit_files(state, &tip, folder.as_ref())?;
    Ok(CommitFilesStart { integration_ref, tip, common, resolved })
}
