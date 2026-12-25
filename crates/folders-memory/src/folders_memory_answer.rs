use std::path::PathBuf;
use wuji_types::{
    AttemptsStopped, BuildDirClone, ConeSet, DiskReport, Dropped, FolderError, FolderLeft, FolderRecord, NeedLog,
    Needed, Oid, Presence, RecordedBase, RemakeStopped, Removed, Restarted, SetAside, SetAsideLeft, SetAsideSwept,
    SweepBuildOutcome, SweptRefs, UnsavedOrSkipped,
};

#[derive(Debug)]
pub enum FoldersMemoryAnswer {
    AttemptsLeft(Result<Vec<String>, FolderError>),
    CloneBuildDirs(Vec<BuildDirClone>),
    Disk(Result<DiskReport, FolderError>),
    DropAttemptsSetAside(Result<(Vec<u32>, Vec<SetAside>), FolderError>),
    DropRequestSetAside(Result<(Dropped, Vec<SetAside>), FolderError>),
    FinishSetAside(Vec<SetAsideLeft>),
    FolderPresence(Result<Presence, FolderError>),
    FolderUnsaved(Result<UnsavedOrSkipped, FolderError>),
    ForceRemoveSetAside(Result<(Dropped, Vec<SetAside>), FolderError>),
    KeepSetAside(Result<(Oid, Oid, Vec<SetAside>), FolderError>),
    MakeAttemptsWaiting(Result<Vec<FolderRecord>, AttemptsStopped>),
    MakeRequestFolderOnWaiting(Result<FolderRecord, FolderError>),
    MakeRequestFolderWaiting(Result<FolderRecord, FolderError>),
    MakeZoneFolderWaiting(Result<FolderRecord, FolderError>),
    MoveFolderWithReceipts(Result<(), FolderError>),
    NarrowWaiting(Result<ConeSet, FolderError>),
    NeedRecords(Result<NeedLog, FolderError>),
    NeedWaiting(Result<Needed, FolderError>),
    ReadFolderRecord(Result<Option<FolderRecord>, FolderError>),
    ReadRecordedBase(Result<Option<RecordedBase>, FolderError>),
    ReadZoneMerge(Result<Option<RecordedBase>, FolderError>),
    RemakeOrphans(Result<Vec<PathBuf>, RemakeStopped>),
    #[allow(clippy::type_complexity)]
    RemoveEveryFolder(Result<(Vec<(PathBuf, Removed)>, Vec<SetAside>), FolderError>),
    RemoveSetAside(Result<(Removed, Vec<SetAside>), FolderError>),
    RestartZoneWaiting(Result<Restarted, FolderError>),
    RewriteRequestBase(Result<FolderRecord, FolderError>),
    SetZoneMerge(Result<(), FolderError>),
    SetZonePathsWaiting(Result<FolderRecord, FolderError>),
    SweepBuild(Result<SweepBuildOutcome, FolderError>),
    SweepRefs(Result<SweptRefs, FolderError>),
    SweepSetAside(Result<SetAsideSwept, FolderError>),
    UninitFolderChecks(Result<Vec<FolderLeft>, FolderError>),
    WidenWaiting(Result<ConeSet, FolderError>),
}
