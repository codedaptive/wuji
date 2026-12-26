use std::path::PathBuf;
use wuji_types::{Oid, ProtectedRef, RecordedBase, SetAside, SweepEstimate, Worktree};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FoldersCall {
    AttemptsLeft { zone: String, request: String },
    CloneBuildDirs { parent: PathBuf, folder: PathBuf, build_dirs: Vec<String> },
    Disk { now: u64, idle_days: u64, zones: Vec<String>, extra_refs: Vec<String>, protected: Vec<ProtectedRef> },
    DropAttemptsSetAside { zone: String, request: String, saved: Vec<(u32, bool)>, actor: String },
    DropRequestSetAside { folder: PathBuf, saved: bool, refused: Vec<PathBuf>, cap: Option<u64>, actor: String },
    FinishSetAside { set_aside: Vec<SetAside> },
    FolderPresence { worktree: Worktree },
    FolderUnsaved { folder: PathBuf, volume: Option<u64> },
    ForceRemoveSetAside { folder: PathBuf, actor: String },
    KeepSetAside { zone: String, request: String, k: u32, saved: Vec<(u32, bool)>, actor: String },
    MakeAttemptsWaiting {
        path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: String, request: String,
        paths: Vec<String>, n: u32,
    },
    MakeCheckoutFolderWaiting {
        path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, parent: String, branch: String,
        paths: Vec<String>, start: Oid,
    },
    MakeRequestFolderOnWaiting {
        path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: String, request: String,
        paths: Vec<String>, base: RecordedBase,
    },
    MakeRequestFolderWaiting {
        path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: String, request: String,
        paths: Vec<String>,
    },
    MakeZoneFolderWaiting {
        path: PathBuf, floor_bytes: u64, sweep: SweepEstimate, actor: String, zone: String, paths: Vec<String>,
        start: Option<Oid>,
    },
    MoveFolderWithReceipts {
        folder: PathBuf, old: Oid, new: Oid, saved: bool, actor: String, index_tree: Option<Oid>,
    },
    NarrowWaiting { folder: PathBuf, paths: Vec<String> },
    NeedCheckoutWaiting { folder: PathBuf, paths: Vec<String> },
    NeedRecords,
    NeedWaiting { folder: PathBuf, paths: Vec<String>, actor: String },
    ReadCheckoutRecord { git_dir: PathBuf },
    ReadFolderRecord { git_dir: PathBuf },
    ReadRecordedBase { git_dir: PathBuf },
    ReadZoneMerge { git_dir: PathBuf },
    RemakeOrphans { zone: String, request: String, actor: String },
    RemoveEveryFolder { actor: String },
    RemoveSetAside {
        folder: PathBuf, saved: bool, refused: Vec<PathBuf>, cap: Option<u64>, origin: Option<String>,
        actor: String,
    },
    RestartZoneWaiting {
        zone: String, start: Oid, origin_branch: String, paths: Vec<String>, actor: String, key: Option<String>,
        protected: Vec<ProtectedRef>,
    },
    RewriteCheckoutBase { folder: PathBuf, base: Oid },
    RewriteRequestBase { folder: PathBuf, base: RecordedBase },
    SetZoneMerge { folder: PathBuf, merge: Option<RecordedBase> },
    SetZonePathsWaiting { folder: PathBuf, paths: Vec<String>, target: Option<Oid> },
    SweepBuild { now: u64, idle_days: u64 },
    SweepRefs { actor: String, zones: Vec<String>, extra_refs: Vec<String>, protected: Vec<ProtectedRef> },
    SweepSetAside,
    UninitFolderChecks,
    WidenWaiting { folder: PathBuf, paths: Vec<String> },
}
