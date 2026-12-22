//! folders: worktrees, sparse paths, widening and narrowing a cone for one run, copy-on-write build output, the
//! disk report and sweeps.
//! The spec that says what folders is: `docs/spec/SPEC-folders.md`.

pub mod attempts;
pub mod build_output;
pub mod cone;
pub mod disk;
pub mod drop_request;
pub mod force_remove;
pub mod make;
pub mod moves;
pub mod need;
pub mod plan;
pub mod presence;
pub mod record;
pub mod remove;
pub mod sweep;
mod teardown;

#[cfg(test)]
mod test_ref_pairs;

pub use attempts::{
    attempts_left, drop_attempts_set_aside, keep_set_aside, make_attempts_waiting, remake_orphans,
    AttemptsStopped, RemakeStopped,
};
pub use build_output::{clone_build_dirs, BuildDirClone};
pub use cone::{narrow_waiting, widen_waiting, ConeSet};
pub use disk::{disk, folder_unsaved, DiskReport, FolderDisk, UnsavedCounts};
pub use drop_request::{drop_request_set_aside, Dropped};
pub use force_remove::force_remove_set_aside;
pub use make::{
    make_request_folder_on_waiting, make_request_folder_waiting, make_zone_folder_waiting, read_recorded_base,
    read_zone_merge, rewrite_request_base, set_zone_merge, set_zone_paths_waiting, FolderError, FolderSetup,
};
pub use moves::{move_folder_with_receipts, restart_zone_waiting, RestartZone, Restarted};
pub use need::{
    check_need_paths, gaps, need_records, need_waiting, requests_made, NeedLog, NeedPathsChecked, NeedRecord, Needed,
};
pub use plan::{FreeDisk, SweepEstimate, SystemFreeDisk, DEFAULT_FLOOR_BYTES};
pub use presence::{folder_presence, GoneEvidence, Presence};
pub use record::{FolderKind, FolderRecord, RecordedBase, RequestPartner};
pub use remove::{remove_every_folder, remove_set_aside, uninit_folder_checks, ContentOn, FolderLeft, Kept, Removed};
pub use sweep::{
    sweep_build, sweep_refs, sweep_set_aside, HeldFolder, HeldReason, SetAsideSwept, SweepBuildOutcome, SweptRefs,
    UnreachableFolder, DEFAULT_BUILD_DIR,
};
pub use teardown::{finish_set_aside, SetAside, SetAsideLeft};
