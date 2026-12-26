use crate::{ops, FoldersMemory};
use std::path::{Path, PathBuf};
use wuji_api::FoldersOps;
use wuji_types::{
    AttemptsStopped, BuildDirClone, CheckoutRecord, ConeSet, DiskReport, Dropped, FolderError, FolderLeft,
    FolderRecord, LockWait, NeedLog, Needed, Oid, Presence, ProtectedRef, RecordedBase, RemakeStopped, Removed,
    RestartZone, Restarted, SetAside, SetAsideLeft, SetAsideSwept, SweepBuildOutcome, SweepEstimate, SweptRefs,
    UnsavedOrSkipped, Worktree,
};

impl FoldersOps for FoldersMemory {
    fn attempts_left(&self, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
        ops::attempts_left(self, zone, request)
    }
    fn clone_build_dirs(&self, parent: &Path, folder: &Path, build_dirs: &[String]) -> Vec<BuildDirClone> {
        ops::clone_build_dirs(self, parent, folder, build_dirs)
    }
    fn disk(
        &self, now: u64, idle_days: u64, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef],
    ) -> Result<DiskReport, FolderError> {
        ops::disk(self, now, idle_days, zones, extra_refs, protected)
    }
    fn drop_attempts_set_aside(
        &self, zone: &str, request: &str, saved: &[(u32, bool)], actor: &str, _: LockWait<'_>,
    ) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
        ops::drop_attempts_set_aside(self, zone, request, saved, actor)
    }
    fn drop_request_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, _: &dyn Fn(&Path) -> bool,
        actor: &str, _: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError> {
        ops::drop_request_set_aside(self, folder, saved, refused, cap, actor)
    }
    fn finish_set_aside(&self, set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
        ops::finish_set_aside(self, set_aside)
    }
    fn folder_presence(&self, worktree: &Worktree) -> Result<Presence, FolderError> {
        ops::folder_presence(self, worktree)
    }
    fn folder_unsaved(&self, folder: &Path, volume: Option<u64>) -> Result<UnsavedOrSkipped, FolderError> {
        ops::folder_unsaved(self, folder, volume)
    }
    fn force_remove_set_aside(
        &self, folder: &Path, actor: &str, _: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError> {
        ops::force_remove_set_aside(self, folder, actor)
    }
    fn keep_set_aside(
        &self, zone: &str, request: &str, k: u32, saved: &[(u32, bool)], actor: &str, _: LockWait<'_>,
    ) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
        ops::keep_set_aside(self, zone, request, k, saved, actor)
    }
    fn make_attempts_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], n: u32, _: LockWait<'_>,
    ) -> Result<Vec<FolderRecord>, AttemptsStopped> {
        ops::make_attempts_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths, n)
    }
    fn make_checkout_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: &str, branch: &str,
        paths: &[String], start: &Oid, _: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError> {
        ops::make_checkout_folder_waiting(self, path, floor_bytes, sweep, actor, parent, branch, paths, start)
    }
    fn make_request_folder_on_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], base: &RecordedBase, _: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        ops::make_request_folder_on_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths, base)
    }
    fn make_request_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], _: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        ops::make_request_folder_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths)
    }
    fn make_zone_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, paths: &[String],
        start: Option<&Oid>, _: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        ops::make_zone_folder_waiting(self, path, floor_bytes, sweep, actor, zone, paths, start)
    }
    fn move_folder_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, saved: bool, actor: &str, index_tree: Option<&Oid>,
        _: &dyn Fn(&Path) -> bool, _: LockWait<'_>,
    ) -> Result<(), FolderError> {
        ops::move_folder_with_receipts(self, folder, old, new, saved, actor, index_tree)
    }
    fn narrow_waiting(&self, folder: &Path, paths: &[String], _: LockWait<'_>) -> Result<ConeSet, FolderError> {
        ops::narrow_waiting(self, folder, paths)
    }
    fn need_records(&self) -> Result<NeedLog, FolderError> {
        ops::need_records(self)
    }
    fn need_waiting(
        &self, folder: &Path, paths: &[String], actor: &str, _: LockWait<'_>,
    ) -> Result<Needed, FolderError> {
        ops::need_waiting(self, folder, paths, actor)
    }
    fn need_checkout_waiting(
        &self, folder: &Path, paths: &[String], _: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError> {
        ops::need_checkout_waiting(self, folder, paths)
    }
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
        ops::read_checkout_record(self, git_dir)
    }
    fn read_folder_record(&self, git_dir: &Path) -> Result<Option<FolderRecord>, FolderError> {
        ops::read_folder_record(self, git_dir)
    }
    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        ops::read_recorded_base(self, git_dir)
    }
    fn read_zone_merge(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        ops::read_zone_merge(self, git_dir)
    }
    fn remake_orphans(
        &self, zone: &str, request: &str, actor: &str, _: LockWait<'_>,
    ) -> Result<Vec<PathBuf>, RemakeStopped> {
        ops::remake_orphans(self, zone, request, actor)
    }
    fn remove_every_folder(
        &self, actor: &str, _: LockWait<'_>,
    ) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError> {
        ops::remove_every_folder(self, actor)
    }
    fn remove_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, _: &dyn Fn(&Path) -> bool,
        origin: Option<&str>, actor: &str, _: LockWait<'_>,
    ) -> Result<(Removed, Vec<SetAside>), FolderError> {
        ops::remove_set_aside(self, folder, saved, refused, cap, origin, actor)
    }
    fn restart_zone_waiting(&self, request: &RestartZone<'_>, _: LockWait<'_>) -> Result<Restarted, FolderError> {
        ops::restart_zone_waiting(self, request)
    }
    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError> {
        ops::rewrite_checkout_base(self, folder, base)
    }
    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
        ops::rewrite_request_base(self, folder, base)
    }
    fn set_zone_merge(&self, folder: &Path, merge: Option<&RecordedBase>) -> Result<(), FolderError> {
        ops::set_zone_merge(self, folder, merge)
    }
    fn set_zone_paths_waiting(
        &self, folder: &Path, paths: &[String], target: Option<&Oid>, _: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        ops::set_zone_paths_waiting(self, folder, paths, target)
    }
    fn sweep_build(&self, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError> {
        ops::sweep_build(self, now, idle_days)
    }
    fn sweep_refs(
        &self, actor: &str, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef], _: LockWait<'_>,
    ) -> Result<SweptRefs, FolderError> {
        ops::sweep_refs(self, actor, zones, extra_refs, protected)
    }
    fn sweep_set_aside(&self) -> Result<SetAsideSwept, FolderError> {
        ops::sweep_set_aside(self)
    }
    fn uninit_folder_checks(&self) -> Result<Vec<FolderLeft>, FolderError> {
        ops::uninit_folder_checks(self)
    }
    fn widen_waiting(&self, folder: &Path, paths: &[String], _: LockWait<'_>) -> Result<ConeSet, FolderError> {
        ops::widen_waiting(self, folder, paths)
    }
}
