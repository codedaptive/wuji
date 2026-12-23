pub(crate) fn group_kill_target(leader_pid: u32) -> Option<i32> {
    match leader_pid {
        0 | 1 => None,
        pid => i32::try_from(pid).ok().map(|pid| -pid),
    }
}
