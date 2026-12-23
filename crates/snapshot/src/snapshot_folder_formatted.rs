use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps, Runner};
use crate::take_snapshot::take_snapshot;
use crate::snapshot_ref_name::snapshot_ref_name;
use crate::run_formatter::run_formatter;
use crate::{Formatter, SnapshotError, SnapshotOutcome, SnapshotTarget};

pub fn snapshot_folder_formatted<G, L, R>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
    runner: &R,
    target: &SnapshotTarget,
    extra_folders: &[String],
    size_cap: u64,
    formatter: Option<&Formatter>,
) -> Result<SnapshotOutcome, SnapshotError>
where
    G: GitRepo + GitObjects + GitHistory + GitFolder + GitRefs + ?Sized,
    L: LogOps + ?Sized,
    R: Runner + ?Sized,
{
    let refname = snapshot_ref_name(target)?;
    let formatted = run_formatter(git, fs, runner, formatter, extra_folders, size_cap)?;
    take_snapshot(git, log, fs, target, extra_folders, size_cap, refname, formatted)
}
