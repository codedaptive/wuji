use super::{
    folders_make_attempts_waiting, folders_make_checkout_folder_waiting, folders_make_request_folder_on_waiting,
    folders_make_request_folder_waiting, folders_make_zone_folder_waiting, Folders,
};
use crate::{
    attempts, build_output, cone, disk, drop_request, force_remove, make, moves, need, presence, remove, sweep, teardown,
};
use std::path::{Path, PathBuf};
use wuji_api::{FoldersOps, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{
    AttemptsStopped, BuildDirClone, CheckoutRecord, ConeSet, DiskReport, Dropped, FolderError, FolderLeft, FolderRecord,
    LockWait, NeedLog, Needed, Oid, Presence, ProtectedRef, RecordedBase, RemakeStopped, Removed, RestartZone,
    Restarted, SetAside, SetAsideLeft, SetAsideSwept, SweepBuildOutcome, SweepEstimate, SweptRefs, UnsavedOrSkipped,
    Worktree,
};

impl<G, L> FoldersOps for Folders<'_, G, L>
where
    G: GitRepo + GitRefs + GitHistory + GitFolder + GitObjects + ?Sized,
    L: LogOps,
{
    fn attempts_left(&self, zone: &str, request: &str) -> Result<Vec<String>, FolderError> {
        attempts::attempts_left(self.git, zone, request)
    }

    fn clone_build_dirs(&self, parent: &Path, folder: &Path, build_dirs: &[String]) -> Vec<BuildDirClone> {
        build_output::clone_build_dirs(self.fs, parent, folder, build_dirs)
    }

    fn disk(
        &self, now: u64, idle_days: u64, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef],
    ) -> Result<DiskReport, FolderError> {
        disk::disk(self.git, self.fs, now, idle_days, zones, extra_refs, protected)
    }

    fn drop_attempts_set_aside(
        &self, zone: &str, request: &str, saved: &[(u32, bool)], actor: &str, wait: LockWait<'_>,
    ) -> Result<(Vec<u32>, Vec<SetAside>), FolderError> {
        attempts::drop_attempts_set_aside(self.git, self.log, self.fs, zone, request, saved, actor, wait)
    }

    fn drop_request_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, receipts: &dyn Fn(&Path) -> bool,
        actor: &str, wait: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError> {
        drop_request::drop_request_set_aside(
            self.git, self.log, self.fs, folder, saved, refused, cap, receipts, actor, wait,
        )
    }

    fn finish_set_aside(&self, set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
        teardown::finish_set_aside(self.fs, set_aside)
    }

    fn folder_presence(&self, worktree: &Worktree) -> Result<Presence, FolderError> {
        presence::folder_presence(self.fs, worktree)
    }

    fn folder_unsaved(&self, folder: &Path, volume: Option<u64>) -> Result<UnsavedOrSkipped, FolderError> {
        disk::folder_unsaved(self.git, self.fs, folder, volume)
    }

    fn force_remove_set_aside(
        &self, folder: &Path, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError> {
        force_remove::force_remove_set_aside(self.git, self.log, self.fs, folder, actor, wait)
    }

    fn keep_set_aside(
        &self, zone: &str, request: &str, k: u32, saved: &[(u32, bool)], actor: &str, wait: LockWait<'_>,
    ) -> Result<(Oid, Oid, Vec<SetAside>), FolderError> {
        attempts::keep_set_aside(self.git, self.log, self.fs, zone, request, k, saved, actor, wait)
    }

    fn make_attempts_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], n: u32, wait: LockWait<'_>,
    ) -> Result<Vec<FolderRecord>, AttemptsStopped> {
        folders_make_attempts_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths, n, wait)
    }

    fn make_checkout_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: &str, branch: &str,
        paths: &[String], start: &Oid, wait: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError> {
        folders_make_checkout_folder_waiting(self, path, floor_bytes, sweep, actor, parent, branch, paths, start, wait)
    }

    fn make_request_folder_on_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], base: &RecordedBase, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        folders_make_request_folder_on_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths, base, wait)
    }

    fn make_request_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        folders_make_request_folder_waiting(self, path, floor_bytes, sweep, actor, zone, request, paths, wait)
    }

    fn make_zone_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, paths: &[String],
        start: Option<&Oid>, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        folders_make_zone_folder_waiting(self, path, floor_bytes, sweep, actor, zone, paths, start, wait)
    }

    fn move_folder_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, saved: bool, actor: &str, index_tree: Option<&Oid>,
        receipts: &dyn Fn(&Path) -> bool, wait: LockWait<'_>,
    ) -> Result<(), FolderError> {
        moves::move_folder_with_receipts(
            self.git, self.log, folder, old, new, saved, actor, index_tree, receipts, wait,
        )
    }

    fn narrow_waiting(&self, folder: &Path, paths: &[String], wait: LockWait<'_>) -> Result<ConeSet, FolderError> {
        cone::narrow_waiting(self.git, self.log, self.fs, folder, paths, wait)
    }

    fn need_records(&self) -> Result<NeedLog, FolderError> {
        need::need_records(self.git, self.fs)
    }

    fn need_waiting(
        &self, folder: &Path, paths: &[String], actor: &str, wait: LockWait<'_>,
    ) -> Result<Needed, FolderError> {
        need::need_waiting(self.git, self.log, self.fs, folder, paths, actor, wait)
    }

    fn need_checkout_waiting(
        &self, folder: &Path, paths: &[String], wait: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError> {
        need::need_checkout_waiting(self.git, self.log, self.fs, folder, paths, wait)
    }

    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError> {
        make::read_checkout_record(self.fs, git_dir)
    }

    fn read_folder_record(&self, git_dir: &Path) -> Result<Option<FolderRecord>, FolderError> {
        make::read_folder_record(self.fs, git_dir)
    }

    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        make::read_recorded_base(self.fs, git_dir)
    }

    fn read_zone_merge(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError> {
        make::read_zone_merge(self.fs, git_dir)
    }

    fn remake_orphans(
        &self, zone: &str, request: &str, actor: &str, wait: LockWait<'_>,
    ) -> Result<Vec<PathBuf>, RemakeStopped> {
        attempts::remake_orphans(self.git, self.log, self.fs, zone, request, actor, wait)
    }

    fn remove_every_folder(
        &self, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError> {
        remove::remove_every_folder(self.git, self.log, self.fs, actor, wait)
    }

    fn remove_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, receipts: &dyn Fn(&Path) -> bool,
        origin: Option<&str>, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Removed, Vec<SetAside>), FolderError> {
        remove::remove_set_aside(
            self.git, self.log, self.fs, folder, saved, refused, cap, receipts, origin, actor, wait,
        )
    }

    fn restart_zone_waiting(&self, request: &RestartZone<'_>, wait: LockWait<'_>) -> Result<Restarted, FolderError> {
        moves::restart_zone_waiting(self.git, self.log, self.fs, request, wait)
    }

    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError> {
        make::rewrite_checkout_base(self.git, self.fs, folder, base)
    }

    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError> {
        make::rewrite_request_base(self.git, self.fs, folder, base)
    }

    fn set_zone_merge(&self, folder: &Path, merge: Option<&RecordedBase>) -> Result<(), FolderError> {
        make::set_zone_merge(self.git, self.fs, folder, merge)
    }

    fn set_zone_paths_waiting(
        &self, folder: &Path, paths: &[String], target: Option<&Oid>, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError> {
        make::set_zone_paths_waiting(self.git, self.log, self.fs, folder, paths, target, wait)
    }

    fn sweep_build(&self, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError> {
        sweep::sweep_build(self.git, self.fs, now, idle_days)
    }

    fn sweep_refs(
        &self, actor: &str, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef], wait: LockWait<'_>,
    ) -> Result<SweptRefs, FolderError> {
        sweep::sweep_refs(self.git, self.log, self.fs, actor, zones, extra_refs, protected, wait)
    }

    fn sweep_set_aside(&self) -> Result<SetAsideSwept, FolderError> {
        sweep::sweep_set_aside(self.git, self.log, self.fs)
    }

    fn uninit_folder_checks(&self) -> Result<Vec<FolderLeft>, FolderError> {
        remove::uninit_folder_checks(self.git, self.fs)
    }

    fn widen_waiting(&self, folder: &Path, paths: &[String], wait: LockWait<'_>) -> Result<ConeSet, FolderError> {
        cone::widen_waiting(self.git, self.log, self.fs, folder, paths, wait)
    }
}
