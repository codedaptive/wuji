mod failure;
mod impl_clock;
#[cfg(test)]
mod impl_clock_tests;
mod impl_entropy;
mod impl_lock_files;
#[cfg(test)]
mod impl_lock_files_tests;
mod impl_op_log_file;
#[cfg(test)]
mod impl_op_log_file_tests;
mod impl_pid_probe;
mod impl_this_process;
mod memory;
mod memory_fail_once;
#[cfg(test)]
mod memory_fail_once_tests;
mod memory_lock;
mod memory_lock_files;
#[cfg(test)]
mod memory_lock_files_tests;
mod memory_log_bytes;
#[cfg(test)]
mod memory_log_bytes_tests;
mod memory_new;
#[cfg(test)]
mod memory_new_tests;
mod memory_set_clock_times;
#[cfg(test)]
mod memory_set_clock_times_tests;
mod memory_set_entropy;
#[cfg(test)]
mod memory_set_entropy_tests;
mod memory_set_host_name;
#[cfg(test)]
mod memory_set_host_name_tests;
mod memory_set_lock_text;
#[cfg(test)]
mod memory_set_lock_text_tests;
mod memory_set_log_bytes;
#[cfg(test)]
mod memory_set_log_bytes_tests;
mod memory_set_pid;
mod memory_set_pid_state;
#[cfg(test)]
mod memory_set_pid_state_tests;
#[cfg(test)]
mod memory_set_pid_tests;
mod memory_store;
#[cfg(test)]
mod memory_store_tests;
mod state;

pub use failure::Failure;
pub use memory::Memory;
