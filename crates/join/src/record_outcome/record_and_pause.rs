use wuji_api::{FileSystem, GitRepo, GitObjects};
use crate::join_state::JoinState;
use crate::pause::pause;
use crate::record_resolutions::record_resolutions;
use wuji_types::{JoinAnswer, ResolvedBase, JoinRunError, Oid};
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn record_and_pause<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    git_dir: &Path,
    folder: &Path,
    mut state: JoinState,
    resolved_tree: &Oid,
    mut next: JoinState,
    not_replayed: Vec<Oid>,
) -> Result<(JoinAnswer, Option<ResolvedBase>), JoinRunError> {
    record_resolutions(git, fs, git_dir, &mut state, resolved_tree)?;
    next.resolutions = state.resolutions;
    pause(git, fs, folder, next, not_replayed).map(|answer| (answer, None))
}
