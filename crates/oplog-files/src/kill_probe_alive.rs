pub(crate) fn kill_probe_alive(pid: u32, kill: impl FnOnce(libc::pid_t) -> Result<(), i32>) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return true;
    };
    if pid == 0 {
        return true;
    }
    match kill(pid) {
        Ok(()) => true,
        Err(errno) => errno != libc::ESRCH,
    }
}
