// codechi:test zit
//! The folders zone's integration tests.
//! index_tree_moves: move_folder_with_receipts with an index tree.
//! set_aside (fixtures in set_aside_support) and removal_receipts: deferred teardown and joined work after a zone rewrite.
//! set_aside_status_error: a git status failure names the folder being torn down.
//! move_held_oplog: a folder move refused by a held oplog lock.
//! move_receipts (fixture in sparse_move_fixture): receipt and non-receipt files in the way of a folder move, and a
//! receipt outside a sparse folder's paths.
//! folders_wait: request folder creation waits for a live folders lock.
//! build_output: copy-on-write build output in request folders.
//! attempts_make, attempts_keep, attempts_drop, attempts_remove, attempts_left, attempts_sweep (fixtures in attempt_support):
//! the attempt folder lifecycle; attempts_remake, attempts_remake_refusals and the orphan cases: remaking attempts.
//! root_files: top-level files given as folder paths.
//! zone_paths: set_zone_paths_waiting replacing a zone folder's sparse paths; set_zone_merge and read_zone_merge.
//! widen_narrow: temporary cone changes in request, zone and attempt folders.
//! need_many: need_waiting with several paths: duplicates, a refused path, the empty list, a repeat that still runs sparse_add.
//! shim_verbs: git shim argument word selection.
//! every_support: shared remove-every and uninit-check fixtures.
//! remove_every: ordered teardown and recovery.
//! uninit_checks: read-only checks for work left in gone folders.
//! Real gitio worktrees, oplog transactions/locks and OS disk queries in disposable TestRepo fixtures.
#[path = "../support/mod.rs"]
mod support;
mod partner_base;
mod make;
mod presence;
mod build_output;
mod repeat;
mod need;
mod need_many;
mod guards;
mod folders_wait;
mod folder_locks;
mod move_support;
mod sparse_move_fixture;
mod move_held_oplog;
mod move_receipts;
mod moves;
mod restart;
mod index_tree_support;
mod index_tree_moves;
mod maintenance_support;
mod removal;
mod drop;
mod force_remove;
mod set_aside;
mod set_aside_status_error;
mod set_aside_support;
mod removal_receipts;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
mod sweeps;
mod sweeps_replayed;
mod disk_cases;
mod attempt_support;
mod every_support;
mod remove_every;
mod uninit_checks;
mod attempts_make;
mod attempts_keep;
mod attempts_drop;
mod attempts_remove;
mod attempts_left;
mod attempts_sweep;
mod attempts_remake;
mod attempts_remake_refusals;
mod root_files;
mod whole;
mod zone_paths;
mod widen_narrow;
// Unix only: runs GIT_WORDS under /bin/sh, the git shim script's shell.
#[cfg(unix)]
mod shim_verbs;

/// The bound the folders ZITs wait for a held folders lock; nothing else holds one in a throwaway repository.
pub(crate) const FOLDERS_WAIT: std::time::Duration = std::time::Duration::from_secs(120);
