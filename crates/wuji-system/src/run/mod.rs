mod decide_formatter_end;
mod decide_formatter_wait;
mod decide_group_kill;
mod decide_job_end;
mod formatter_end;
mod formatter_wait;
#[cfg(unix)]
mod group_kill_target;
#[cfg(windows)]
mod job;
#[cfg(windows)]
mod job_drop;
#[cfg(windows)]
mod job_start;
#[cfg(windows)]
mod job_terminate;
mod kept_bytes;
#[cfg(unix)]
mod kill_process_group;
mod leader_state;
#[cfg(unix)]
mod peek_exit_call;
mod peek_leader_exit;
mod read_capped;
#[cfg(windows)]
mod resume_threads;
mod run_child;
mod stderr_cap;
#[cfg(unix)]
mod waitid_args;
#[cfg(test)]
mod decide_formatter_end_tests;
#[cfg(test)]
mod decide_formatter_wait_tests;
#[cfg(test)]
mod decide_group_kill_tests;
#[cfg(test)]
mod decide_job_end_tests;
#[cfg(all(test, unix))]
mod group_kill_target_tests;
#[cfg(test)]
mod kept_bytes_tests;
#[cfg(all(test, unix))]
mod peek_exit_call_tests;
#[cfg(test)]
mod read_capped_tests;

pub(crate) use run_child::run_child;
