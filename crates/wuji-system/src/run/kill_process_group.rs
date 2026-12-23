use std::io;

use super::group_kill_target::group_kill_target;

const SIGKILL: i32 = 9;
const ESRCH: i32 = 3;

extern "C" {
    fn kill(pid: i32, sig: i32) -> i32;
}

pub(crate) fn kill_process_group(leader_pid: u32) -> io::Result<()> {
    let Some(target) = group_kill_target(leader_pid) else {
        return Ok(());
    };
    // SAFETY: kill takes two integers and reads or writes no memory of this process.
    if unsafe { kill(target, SIGKILL) } == 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    match error.raw_os_error() {
        Some(ESRCH) => Ok(()),
        _ => Err(error),
    }
}
