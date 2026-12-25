use super::{folder_setup, Folders};
use crate::make;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{FolderError, FolderRecord, LockWait, RecordedBase, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(super) fn folders_make_request_folder_on_waiting<G, L>(
    folders: &Folders<'_, G, L>, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str,
    request: &str, paths: &[String], base: &RecordedBase, wait: LockWait<'_>,
) -> Result<FolderRecord, FolderError>
where
    G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized,
    L: LogOps,
{
    let setup = folder_setup(folders, path, floor_bytes, sweep, actor);
    make::make_request_folder_on_waiting(&setup, folders.log, zone, request, paths, base, wait)
}
