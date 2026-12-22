use wuji_api::PidProbe;
use wuji_types::{LockError, RenameError};
#[cfg(any(unix, test))]
use wuji_types::PidState;

mod at;
mod decide_file_action;
mod decide_folder_action;
#[cfg(unix)]
mod decide_pid_state;
mod file_action;
mod files;
mod folder_action;
mod folder_moved;
mod host_name;
mod io_error;
mod kill_pid_probe;
#[cfg(unix)]
mod kill_probe_alive;
mod lines_from_end;
mod lock_folder;
mod log_file;
mod move_old_files;
mod move_store_folder;
mod new_store_folder;
mod of_lock;
mod old_folder_left;
mod old_new_files;
mod old_store_folder;
mod oplog_path;
mod parse_host_name;
#[cfg(any(target_os = "linux", test))]
mod parse_proc_stat;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod process_info;
mod rename_lost_race;
mod store;
#[cfg(target_os = "macos")]
mod sysctl_process_info;
#[cfg(any(not(unix), test))]
mod system32_program;
mod system_clock;
mod system_entropy;
mod system_process;
#[cfg(any(not(unix), test))]
mod tasklist_pid_alive;
mod unix_now;

pub use files::Files;
pub use folder_moved::FolderMoved;
pub use host_name::host_name;
pub use kill_pid_probe::KillPidProbe;
pub use lock_folder::LockFolder;
pub use log_file::LogFile;
pub use move_store_folder::move_store_folder;
pub use old_folder_left::old_folder_left;
pub use oplog_path::oplog_path;
pub use system_clock::SystemClock;
pub use system_entropy::SystemEntropy;
pub use system_process::SystemProcess;
pub use unix_now::unix_now;

use decide_file_action::decide_file_action;
use decide_folder_action::decide_folder_action;
#[cfg(unix)]
use decide_pid_state::decide_pid_state;
use file_action::FileAction;
use folder_action::FolderAction;
#[cfg(unix)]
use kill_probe_alive::kill_probe_alive;
use move_old_files::move_old_files;
use new_store_folder::NEW_STORE_FOLDER;
use old_new_files::OLD_NEW_FILES;
use old_store_folder::OLD_STORE_FOLDER;
use parse_host_name::parse_host_name;
#[cfg(any(target_os = "linux", test))]
use parse_proc_stat::parse_proc_stat;
use rename_lost_race::rename_lost_race;
#[cfg(target_os = "macos")]
use sysctl_process_info::sysctl_process_info;
#[cfg(any(not(unix), test))]
use system32_program::system32_program;
#[cfg(any(not(unix), test))]
use tasklist_pid_alive::tasklist_pid_alive;

#[cfg(test)]
mod decide_file_action_tests;
#[cfg(test)]
mod decide_folder_action_tests;
#[cfg(all(test, unix))]
mod decide_pid_state_tests;
#[cfg(all(test, unix))]
mod kill_probe_alive_tests;
#[cfg(test)]
mod lines_from_end_tests;
#[cfg(test)]
mod parse_host_name_tests;
#[cfg(test)]
mod parse_proc_stat_tests;
#[cfg(test)]
mod rename_lost_race_tests;
#[cfg(test)]
mod system32_program_tests;
#[cfg(test)]
mod tasklist_pid_alive_tests;
