mod acquire_lock;
mod acquire_waiting;
mod acquired_lock;
mod current_lock_record;
mod decide_lock_staleness;
mod decide_lock_wait;
#[cfg(unix)]
mod decide_pid_state;
mod decode_lock_record;
mod encode_lock_record;
mod folder_id_is_valid;
mod host_name;
mod io_error;
mod kill_pid_probe;
#[cfg(unix)]
mod kill_probe_alive;
mod lock_error;
mod lock_error_display;
mod lock_error_removed_guards;
mod lock_error_source;
mod lock_error_with_removed_guards;
mod lock_file_name;
mod lock_name;
mod lock_name_is_queued;
mod lock_path;
mod lock_record;
mod lock_staleness;
mod lock_wait;
mod max_name_bytes;
mod next_ticket_order;
mod order;
mod orders;
mod parse_host_name;
#[cfg(any(target_os = "linux", test))]
mod parse_proc_stat;
mod pid_probe;
mod pid_state;
mod predecessor;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod process_info;
mod read_lock_file;
mod release_lock;
#[cfg(target_os = "macos")]
mod sysctl_process_info;
mod system32_program;
mod take_over_stale_lock;
mod takeover_guard_path;
mod tasklist_pid_alive;
mod ticket;
mod ticket_check;
mod ticket_drop;
mod ticket_enter;
mod ticket_path;
mod try_lock;
mod wait_for_lock;
mod write_new_lock_file;
mod zone_is_valid;

#[cfg(test)]
mod decide_lock_staleness_tests;
#[cfg(test)]
mod decide_lock_wait_tests;
#[cfg(all(test, unix))]
mod decide_pid_state_tests;
#[cfg(test)]
mod decode_lock_record_tests;
#[cfg(test)]
mod encode_lock_record_tests;
#[cfg(test)]
mod folder_id_is_valid_tests;
#[cfg(test)]
mod io_error_tests;
#[cfg(all(test, unix))]
mod kill_probe_alive_tests;
#[cfg(test)]
mod lock_error_display_tests;
#[cfg(test)]
mod lock_error_removed_guards_tests;
#[cfg(test)]
mod lock_error_source_tests;
#[cfg(test)]
mod lock_error_with_removed_guards_tests;
#[cfg(test)]
mod lock_file_name_tests;
#[cfg(test)]
mod lock_name_is_queued_tests;
#[cfg(test)]
mod lock_path_tests;
#[cfg(test)]
mod max_name_bytes_tests;
#[cfg(test)]
mod next_ticket_order_tests;
#[cfg(test)]
mod orders_tests;
#[cfg(test)]
mod parse_host_name_tests;
#[cfg(test)]
mod parse_proc_stat_tests;
#[cfg(test)]
mod predecessor_tests;
#[cfg(test)]
mod record_for_tests;
#[cfg(test)]
mod system32_program_tests;
#[cfg(test)]
mod takeover_guard_path_tests;
#[cfg(test)]
mod tasklist_pid_alive_tests;
#[cfg(test)]
mod ticket_path_tests;
#[cfg(test)]
mod wait_for_lock_tests;
#[cfg(test)]
mod zone_is_valid_tests;

pub use acquire_lock::acquire_lock;
pub use acquired_lock::AcquiredLock;
pub use decode_lock_record::decode_lock_record;
pub use folder_id_is_valid::folder_id_is_valid;
pub use host_name::host_name;
pub use kill_pid_probe::KillPidProbe;
pub use lock_error::LockError;
pub use lock_name::LockName;
pub use lock_path::lock_path;
pub use lock_record::LockRecord;
pub use max_name_bytes::MAX_NAME_BYTES;
pub use pid_probe::PidProbe;
pub use pid_state::PidState;
pub use release_lock::release_lock;
pub use zone_is_valid::zone_is_valid;

pub(crate) use acquire_waiting::acquire_waiting;
pub(crate) use current_lock_record::current_lock_record;
pub(crate) use decide_lock_staleness::decide_lock_staleness;
pub(crate) use decide_lock_wait::decide_lock_wait;
#[cfg(unix)]
pub(crate) use decide_pid_state::decide_pid_state;
pub(crate) use encode_lock_record::encode_lock_record;
#[cfg(unix)]
pub(crate) use kill_probe_alive::kill_probe_alive;
pub(crate) use lock_file_name::lock_file_name;
pub(crate) use lock_staleness::LockStaleness;
pub(crate) use lock_wait::LockWait;
pub(crate) use parse_host_name::parse_host_name;
#[cfg(any(target_os = "linux", test))]
use parse_proc_stat::parse_proc_stat;
#[cfg(target_os = "macos")]
use sysctl_process_info::sysctl_process_info;
#[cfg_attr(unix, allow(unused_imports))]
pub(crate) use system32_program::system32_program;
pub(crate) use takeover_guard_path::takeover_guard_path;
#[cfg_attr(unix, allow(unused_imports))]
pub(crate) use tasklist_pid_alive::tasklist_pid_alive;
