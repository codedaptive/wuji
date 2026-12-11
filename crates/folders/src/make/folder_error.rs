//! Every way making a folder, reading or rewriting what a request folder stands on with read_recorded_base or
//! rewrite_request_base, making attempt folders with make_attempts_waiting, keeping one with keep_set_aside,
//! dropping them with drop_attempts_set_aside, remaking orphan attempt folders with remake_orphans,
//! widening one with need_waiting, reading the widenings with need_records, setting a zone folder's paths with
//! set_zone_paths_waiting, reading or setting its merge with read_zone_merge or set_zone_merge, widening or narrowing
//! a folder's cone for one run with widen_waiting or narrow_waiting, moving one with move_folder_with_receipts,
//! removing one with remove_set_aside, removing every folder with remove_every_folder, reading the folders uninit
//! cannot read from files with uninit_folder_checks, or measuring, counting unsaved work or sweeping with disk,
//! folder_unsaved, sweep_build or sweep_refs can be refused.
//! A bare type; folder_error_display_tests exercises each variant's text, folder_error_source_tests its source.
//! Past the 150-line limit: it is one enum, and Rust declares an enum with all its variants and their docs in one
//! place, so they cannot be split across files.

use std::path::PathBuf;

use gitio::{GitError, Oid};
use oplog::{LockError, OplogError};

use crate::plan::{BelowFloor, PlanError};
use crate::record::{FolderRecord, RecordError};

/// A refusal from make_zone_folder_waiting, make_request_folder_waiting, make_request_folder_on_waiting,
/// read_recorded_base, rewrite_request_base, make_attempts_waiting, keep_set_aside, drop_attempts_set_aside,
/// remake_orphans, need_waiting, need_records, set_zone_paths_waiting, read_zone_merge, set_zone_merge,
/// widen_waiting, narrow_waiting, move_folder_with_receipts, remove_set_aside, remove_every_folder,
/// uninit_folder_checks, disk, folder_unsaved, sweep_build or sweep_refs.
/// Debug only: io::Error, OplogError and LockError are neither Clone nor Eq.
#[derive(Debug)]
pub enum FolderError {
    /// A zone, partner zone or request name, a sparse path, or an attempt count of 0, the plan refused; for
    /// set_zone_merge, also a merge with no partners or with a request partner; for widen_waiting, also a path not
    /// in the repository at the folder's commit; for set_zone_paths_waiting and narrow_waiting, also a sparse folder
    /// turned whole in place (its paths gaining "."); for widen_waiting and need_waiting, also "." itself; for need_waiting, also an empty list.
    Plan(PlanError),
    /// The folder record at `path` is not one Wuji writes.
    Record { path: PathBuf, error: RecordError },
    /// A git run failed.
    Git(GitError),
    /// The op log refused to log or apply an op.
    Oplog(OplogError),
    /// The folders lock could not be taken or released, or this host's name could not be read.
    Lock(LockError),
    /// Free disk is under the floor; nothing was written.
    BelowFloor(BelowFloor),
    /// Free disk at `path` could not be read.
    DiskProbe { path: PathBuf, reason: String },
    /// `path` is already a folder, and its record differs from the one asked for in more than its base and needed
    /// paths; or make_request_folder_on_waiting found it the same folder at the same base but recording other
    /// partners (a no-partner call at the zone tip on a folder whose record holds no partners refills as
    /// make_request_folder_waiting does); or set_zone_merge found a request or attempt folder, or widen_waiting or
    /// narrow_waiting an attempt folder.
    DifferentFolder { path: PathBuf, existing: FolderRecord },
    /// `path` is in the way and is not a folder Wuji made.
    NotAFolder { path: PathBuf, reason: String },
    /// The folder's branch is checked out in the worktree at `path`.
    BranchCheckedOut { branch: String, path: PathBuf },
    /// The folder's branch already exists at another commit, or was not made by Wuji at this one, so it
    /// could not be made; or make_request_folder_on_waiting was asked for another base than the folder at its path
    /// records (a no-partner call at the zone tip on a folder whose record holds no partners refills as
    /// make_request_folder_waiting does).
    BranchExists { branch: String },
    /// The zone branch a folder is cut from does not exist.
    ZoneBranchMissing { branch: String },
    /// The request branch (short name) that attempts are cut from, or that keep_set_aside moves, does not exist.
    RequestBranchMissing { branch: String },
    /// keep_set_aside found no attempt branch (short name) for the attempt asked for.
    AttemptMissing { branch: String },
    /// keep_set_aside or drop_attempts_set_aside refused: the attempt folders at `paths` are not marked saved by the
    /// caller; an attempt with no folder is never named; nothing was touched.
    AttemptsUnsaved { paths: Vec<PathBuf> },
    /// remove_set_aside refused the request folder at `path`: attempt branches (full names) or attempt folders (paths,
    /// as display text) of its request remain; nothing changed.
    AttemptsRemain { path: PathBuf, attempts: Vec<String> },
    /// keep_set_aside or drop_attempts_set_aside refused: the attempt folders at `paths` have lost their try branch
    /// (orphans); nothing was touched; next step: remake_orphans, which the caller runs.
    OrphanAttempt { paths: Vec<PathBuf> },
    /// remake_orphans refused: the orphan attempt folders at `paths` have no trysnap ref, or its commit has no
    /// parent, so Wuji holds no copy of them; nothing changed; next step: copy out anything wanted, then remove
    /// each folder by hand.
    OrphanWithoutSnapshot { paths: Vec<PathBuf> },
    /// keep_set_aside refused: request branch `branch` has commits the kept attempt's branch `attempt` does not hold,
    /// so moving it would drop them; nothing was touched.
    RequestMovedOn { branch: String, attempt: String },
    /// remove_set_aside refused the folder at `path`: it is attempt `k`'s folder, and keep_set_aside removes attempt
    /// folders; or rewrite_request_base refused it, since it rewrites request folders only.
    AttemptFolder { path: PathBuf, k: u32 },
    /// The folder at `path` holds work that is not saved; for set_zone_paths_waiting, its index has unmerged entries;
    /// nothing ran.
    NotSaved { path: PathBuf },
    /// git refused to move the folder at `path` over local changes at `paths`; nothing changed, and nothing logged
    /// except, when its branch was at the old tip, one folder-move op closed failed as step-refused. For a new whole
    /// folder, fill_folder's index refresh refused over a path in the way. Also remove_set_aside, remove_every_folder,
    /// keep_set_aside and drop_attempts_set_aside refusing a folder with changed, untracked or
    /// conflicted `paths`: nothing moved, its lock file as it was.
    MoveRefused { path: PathBuf, paths: Vec<PathBuf> },
    /// The folder's branch is at neither tip of the move; `at` is None when it has no commit.
    BranchElsewhere {
        branch: String,
        at: Option<Oid>,
        old: Oid,
        new: Oid,
    },
    /// remove_set_aside refused the folder at `path`: its work is not saved, or the snapshot size cap (`cap` bytes,
    /// None when the caller does not know it) refused the files at `refused`, so they are in no snapshot.
    NotRemovedUnsaved {
        path: PathBuf,
        refused: Vec<PathBuf>,
        cap: Option<u64>,
    },
    /// remove_set_aside refused the folder at `path`: its branch is not contained in its zone branch, so its work has
    /// not joined, and the receipts-joined rule does not take it as joined (SPEC-folders WO-folders-5 "Joined"). Both
    /// are full ref names.
    NotJoined {
        path: PathBuf,
        branch: String,
        zone_branch: String,
    },
    /// remove_set_aside or rewrite_request_base refused the folder at `path`: it is `zone`'s standing folder, and each
    /// takes request folders only.
    ZoneFolder { path: PathBuf, zone: String },
    /// The ref `refname` was not where it was read when sweep_refs' delete op ran, so the op log deleted nothing;
    /// `at` is where it is now (None when absent). keep_set_aside and drop_attempts_set_aside return AttemptRefsLeft
    /// for this case, and remove_set_aside (delete_folder_refs) and drop_request_set_aside (apply_drop) return
    /// RemovedRefsLeft.
    RefMoved { refname: String, at: Option<Oid> },
    /// keep_set_aside or drop_attempts_set_aside removed the attempt folders at `removed` in its op's step (empty when
    /// none was left to remove), but the op moved nothing because the ref `moved` was not where it was read
    /// (`at`: where it is now, None when absent); every attempt branch is kept.
    AttemptRefsLeft {
        moved: String,
        at: Option<Oid>,
        removed: Vec<PathBuf>,
    },
    /// remove_set_aside or drop_request_set_aside took the folder at `path` away, but the ref `moved` was not
    /// where it was read when the delete op ran (`at`: where it is now, None when absent), so neither `branch` nor its
    /// snapshot ref was deleted (and a drop created no kept ref). A removed branch has joined, so the work they hold
    /// is in the zone; a dropped one may not have, and its work stays in `branch`. A ref sweep (sweep_refs) deletes
    /// both once nothing holds the branch and it is still contained in its zone, which a branch joined by receipts
    /// alone is not.
    RemovedRefsLeft {
        path: PathBuf,
        branch: String,
        moved: String,
        at: Option<Oid>,
    },
    /// sweep_refs refused the caller's extra ref `refname` for `reason` (a phrase that follows the name): it is
    /// under refs/heads/, refs/wuji/ (but refs/wuji/dropped/) or refs/remotes/, or protected; nothing was swept.
    ExtraRefRefused { refname: String, reason: String },
    /// remove_set_aside or remove_every_folder refused the folder at `path`, or keep_set_aside or
    /// drop_attempts_set_aside refused an attempt
    /// folder: it cannot be reached
    /// now (an lstat error other than not found, no answering ancestor, an ancestor on another volume, or a record
    /// with no volume), `why` says which; nothing changed.
    FolderUnreachable { path: PathBuf, why: String },
    /// An op log record closed as refused by its step (oplog's OpResult::StepRefused), with the step's `why`; no
    /// ref moved. Also remove_every_folder's folder-remove op answered Repeated, whose step did not run.
    StepRefused { why: String },
    /// A file system call on `path` failed.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}
