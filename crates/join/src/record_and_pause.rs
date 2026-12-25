use wuji_api::{FileSystem, GitRepo, GitObjects};
use crate::join_state::JoinState;
use crate::pause::pause;
use crate::record_resolutions::record_resolutions;
use crate::{JoinAnswer, ResolvedBase};
use wuji_types::{JoinRunError, Oid};
use std::path::Path;

pub(crate) fn record_and_pause<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    git_dir: &Path,
    folder: &Path,
    mut state: JoinState,
    resolved_tree: &Oid,
    mut next: JoinState,
) -> Result<(JoinAnswer, Option<ResolvedBase>), JoinRunError> {
    record_resolutions(git, fs, git_dir, &mut state, resolved_tree)?;
    next.resolutions = state.resolutions;
    pause(git, fs, folder, next).map(|answer| (answer, None))
}
