use super::{folder_setup, Folders};
use crate::make;
use std::path::PathBuf;
use wuji_api::{GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{CheckoutRecord, FolderError, LockWait, Oid, SweepEstimate};

#[allow(clippy::too_many_arguments)]
pub(super) fn folders_make_checkout_folder_waiting<G, L>(
    folders: &Folders<'_, G, L>, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: &str,
    branch: &str, paths: &[String], start: &Oid, wait: LockWait<'_>,
) -> Result<CheckoutRecord, FolderError>
where
    G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized,
    L: LogOps,
{
    let setup = folder_setup(folders, path, floor_bytes, sweep, actor);
    make::make_checkout_folder_waiting(&setup, folders.log, parent, branch, paths, start, wait)
}
