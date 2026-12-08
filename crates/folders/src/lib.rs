//! folders: worktrees, sparse paths, widening and narrowing a cone for one run, copy-on-write build output, the
//! disk report and sweeps.
//! The spec that says what folders is: `docs/spec/SPEC-folders.md`.

pub mod attempts;
pub mod build_output;
pub mod cone;
pub mod disk;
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

pub use attempts::{attempts_left, drop_attempts, keep, make_attempts, remake_orphans};
pub use build_output::{clone_build_dirs, BuildDirClone};
pub use cone::{narrow, widen, ConeSet};
pub use disk::{disk, folder_unsaved, DiskReport, FolderDisk, UnsavedCounts};
pub use make::{
    make_request_folder, make_request_folder_on, make_zone_folder, read_recorded_base, read_zone_merge,
    rewrite_request_base, set_zone_merge, set_zone_paths, FolderError, FolderSetup,
};
pub use moves::move_folder;
pub use need::{gaps, need, need_records, requests_made, NeedLog, NeedRecord};
pub use plan::{FreeDisk, SweepEstimate, SystemFreeDisk, DEFAULT_FLOOR_BYTES};
pub use presence::{folder_presence, GoneEvidence, Presence};
pub use record::{FolderKind, FolderRecord, RecordedBase, RequestPartner};
pub use remove::{remove, Removed};
pub use sweep::{sweep_build, sweep_refs, SweepBuildOutcome, SweptRefs, UnreachableFolder, DEFAULT_BUILD_DIR};
