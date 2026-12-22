use std::path::PathBuf;

use gitio::{GitError, Oid};
use oplog::{LockError, OplogError};

use crate::plan::{BelowFloor, PlanError};
use crate::record::{FolderRecord, RecordError};

#[derive(Debug)]
pub enum FolderError {
    Plan(PlanError),
    Record { path: PathBuf, error: RecordError },
    Git(GitError),
    Oplog(OplogError),
    Lock(LockError),
    BelowFloor(BelowFloor),
    DiskProbe { path: PathBuf, reason: String },
    DifferentFolder { path: PathBuf, existing: FolderRecord },
    NotAFolder { path: PathBuf, reason: String },
    RemovedMeanwhile { folder: PathBuf },
    BranchCheckedOut { branch: String, path: PathBuf },
    BranchExists { branch: String },
    ZoneBranchMissing { branch: String },
    RequestBranchMissing { branch: String },
    AttemptMissing { branch: String },
    AttemptsUnsaved { paths: Vec<PathBuf> },
    AttemptsRemain { path: PathBuf, attempts: Vec<String> },
    OrphanAttempt { paths: Vec<PathBuf> },
    OrphanWithoutSnapshot { paths: Vec<PathBuf> },
    RequestMovedOn { branch: String, attempt: String },
    AttemptFolder { path: PathBuf, k: u32 },
    NotSaved { path: PathBuf },
    MoveRefused { path: PathBuf, paths: Vec<PathBuf> },
    BranchElsewhere {
        branch: String,
        at: Option<Oid>,
        old: Oid,
        new: Oid,
    },
    NotRemovedUnsaved {
        path: PathBuf,
        refused: Vec<PathBuf>,
        cap: Option<u64>,
    },
    NotJoined {
        path: PathBuf,
        branch: String,
        zone_branch: String,
    },
    ZoneFolder { path: PathBuf, zone: String },
    RefMoved { refname: String, at: Option<Oid> },
    AttemptRefsLeft {
        moved: String,
        at: Option<Oid>,
        removed: Vec<PathBuf>,
    },
    RemovedRefsLeft {
        path: PathBuf,
        branch: String,
        moved: String,
        at: Option<Oid>,
    },
    ExtraRefRefused { refname: String, reason: String },
    FolderUnreachable { path: PathBuf, why: String },
    StepRefused { why: String },
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}
