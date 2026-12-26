use std::path::{Path, PathBuf};
use wuji_types::{
    AttemptsStopped, BuildDirClone, CheckoutRecord, ConeSet, DiskReport, Dropped, FolderError, FolderLeft, FolderRecord,
    LockWait, NeedLog, Needed, Oid, Presence, ProtectedRef, RecordedBase, RemakeStopped, Removed, RestartZone,
    Restarted, SetAside, SetAsideLeft, SetAsideSwept, SweepBuildOutcome, SweepEstimate, SweptRefs, UnsavedOrSkipped,
    Worktree,
};

pub trait FoldersOps {
    fn attempts_left(&self, zone: &str, request: &str) -> Result<Vec<String>, FolderError>;
    fn clone_build_dirs(&self, parent: &Path, folder: &Path, build_dirs: &[String]) -> Vec<BuildDirClone>;
    fn disk(
        &self, now: u64, idle_days: u64, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef],
    ) -> Result<DiskReport, FolderError>;
    fn drop_attempts_set_aside(
        &self, zone: &str, request: &str, saved: &[(u32, bool)], actor: &str, wait: LockWait<'_>,
    ) -> Result<(Vec<u32>, Vec<SetAside>), FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn drop_request_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, receipts: &dyn Fn(&Path) -> bool,
        actor: &str, wait: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError>;
    fn finish_set_aside(&self, set_aside: &[SetAside]) -> Vec<SetAsideLeft>;
    fn folder_presence(&self, worktree: &Worktree) -> Result<Presence, FolderError>;
    fn folder_unsaved(&self, folder: &Path, volume: Option<u64>) -> Result<UnsavedOrSkipped, FolderError>;
    fn force_remove_set_aside(
        &self, folder: &Path, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Dropped, Vec<SetAside>), FolderError>;
    fn keep_set_aside(
        &self, zone: &str, request: &str, k: u32, saved: &[(u32, bool)], actor: &str, wait: LockWait<'_>,
    ) -> Result<(Oid, Oid, Vec<SetAside>), FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn make_attempts_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], n: u32, wait: LockWait<'_>,
    ) -> Result<Vec<FolderRecord>, AttemptsStopped>;
    #[allow(clippy::too_many_arguments)]
    fn make_checkout_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: &str, branch: &str,
        paths: &[String], start: &Oid, wait: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn make_request_folder_on_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], base: &RecordedBase, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn make_request_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, request: &str,
        paths: &[String], wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn make_zone_folder_waiting(
        &self, path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: &str, paths: &[String],
        start: Option<&Oid>, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn move_folder_with_receipts(
        &self, folder: &Path, old: &Oid, new: &Oid, saved: bool, actor: &str, index_tree: Option<&Oid>,
        receipts: &dyn Fn(&Path) -> bool, wait: LockWait<'_>,
    ) -> Result<(), FolderError>;
    fn narrow_waiting(&self, folder: &Path, paths: &[String], wait: LockWait<'_>) -> Result<ConeSet, FolderError>;
    fn need_records(&self) -> Result<NeedLog, FolderError>;
    fn need_waiting(
        &self, folder: &Path, paths: &[String], actor: &str, wait: LockWait<'_>,
    ) -> Result<Needed, FolderError>;
    fn need_checkout_waiting(
        &self, folder: &Path, paths: &[String], wait: LockWait<'_>,
    ) -> Result<CheckoutRecord, FolderError>;
    fn read_checkout_record(&self, git_dir: &Path) -> Result<Option<CheckoutRecord>, FolderError>;
    fn read_folder_record(&self, git_dir: &Path) -> Result<Option<FolderRecord>, FolderError>;
    fn read_recorded_base(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError>;
    fn read_zone_merge(&self, git_dir: &Path) -> Result<Option<RecordedBase>, FolderError>;
    fn remake_orphans(
        &self, zone: &str, request: &str, actor: &str, wait: LockWait<'_>,
    ) -> Result<Vec<PathBuf>, RemakeStopped>;
    #[allow(clippy::type_complexity)]
    fn remove_every_folder(
        &self, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError>;
    #[allow(clippy::too_many_arguments)]
    fn remove_set_aside(
        &self, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>, receipts: &dyn Fn(&Path) -> bool,
        origin: Option<&str>, actor: &str, wait: LockWait<'_>,
    ) -> Result<(Removed, Vec<SetAside>), FolderError>;
    fn restart_zone_waiting(&self, request: &RestartZone<'_>, wait: LockWait<'_>) -> Result<Restarted, FolderError>;
    fn rewrite_checkout_base(&self, folder: &Path, base: &Oid) -> Result<CheckoutRecord, FolderError>;
    fn rewrite_request_base(&self, folder: &Path, base: &RecordedBase) -> Result<FolderRecord, FolderError>;
    fn set_zone_merge(&self, folder: &Path, merge: Option<&RecordedBase>) -> Result<(), FolderError>;
    fn set_zone_paths_waiting(
        &self, folder: &Path, paths: &[String], target: Option<&Oid>, wait: LockWait<'_>,
    ) -> Result<FolderRecord, FolderError>;
    fn sweep_build(&self, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError>;
    fn sweep_refs(
        &self, actor: &str, zones: &[String], extra_refs: &[String], protected: &[ProtectedRef], wait: LockWait<'_>,
    ) -> Result<SweptRefs, FolderError>;
    fn sweep_set_aside(&self) -> Result<SetAsideSwept, FolderError>;
    fn uninit_folder_checks(&self) -> Result<Vec<FolderLeft>, FolderError>;
    fn widen_waiting(&self, folder: &Path, paths: &[String], wait: LockWait<'_>) -> Result<ConeSet, FolderError>;
}
