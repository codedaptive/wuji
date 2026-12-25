use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use crate::take_snapshot::take_snapshot;
use wuji_types::snapshot_ref_name;
use wuji_types::{SnapshotError, SnapshotOutcome, SnapshotTarget};

pub fn snapshot_folder<G, L>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
) -> Result<SnapshotOutcome, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
    L: LogOps + ?Sized,
{
    take_snapshot(git, log, fs, target, extra_folders, size_cap, snapshot_ref_name(target)?, None)
}
