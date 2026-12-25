use super::{folder_setup, Folders};
use crate::attempts;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{AttemptsStopped, FolderRecord, LockWait, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(super) fn folders_make_attempts_waiting<G, L>(
    folders: &Folders<'_, G, L>, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    request: &str, paths: &[String], n: u32, wait: LockWait<'_>,
) -> Result<Vec<FolderRecord>, AttemptsStopped>
where
    G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized,
    L: LogOps,
{
    let setup = folder_setup(folders, path, floor_bytes, sweep, actor);
    attempts::make_attempts_waiting(&setup, folders.log, zone, request, paths, n, wait)
}
