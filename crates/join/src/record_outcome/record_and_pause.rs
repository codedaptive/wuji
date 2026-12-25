use wuji_api::{FileSystem, GitRepo, GitObjects};
use crate::pause::pause;
use crate::record_outcome::pause_record::PauseRecord;
use crate::record_resolutions::record_resolutions;
use wuji_types::{JoinAnswer, ResolvedBase, JoinRunError};
use std::path::Path;

pub(crate) fn record_and_pause<G: ?Sized + GitRepo + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    git_dir: &Path,
    folder: &Path,
    record: PauseRecord,
) -> Result<(JoinAnswer, Option<ResolvedBase>), JoinRunError> {
    let PauseRecord { mut state, resolved_tree, mut next, not_replayed } = record;
    record_resolutions(git, fs, git_dir, &mut state, &resolved_tree)?;
    next.resolutions = state.resolutions;
    pause(git, fs, folder, next, not_replayed).map(|answer| (answer, None))
}
