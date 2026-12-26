// codechi:test zit
#[path = "../support/mod.rs"]
mod support;
mod partner_base;
mod checkout;
mod checkout_need;
mod checkout_refusals;
mod make;
mod make_symlink;
mod presence;
mod repeat;
mod need;
mod need_many;
mod guards;
mod folders_wait;
mod folder_locks;
mod move_support;
mod move_held_oplog;
mod move_receipts;
mod moves;
mod restart;
mod index_tree_support;
mod index_tree_moves;
mod maintenance_support;
mod removal;
#[cfg(unix)]
mod partly_removed_real_git;
mod drop;
mod force_remove;
mod force_remove_zero_head;
mod set_aside;
mod set_aside_status_error;
mod set_aside_support;
mod removal_receipts;
mod sweeps;
mod sweeps_replayed;
mod disk_cases;
mod disk_unreadable_folder;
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
mod attempts_drop_keep_refusals;
mod record_reads;
mod root_files;
mod whole;
mod zone_paths;
mod widen_narrow;
mod folders_ops;

pub(crate) const FOLDERS_WAIT: wuji_types::LockWait<'static> = wuji_types::LockWait {
    bound: std::time::Duration::from_secs(120),
    notify: &|_, _| {},
};
pub(crate) const NO_WAIT: wuji_types::LockWait<'static> = wuji_types::LockWait {
    bound: std::time::Duration::ZERO,
    ..FOLDERS_WAIT
};
