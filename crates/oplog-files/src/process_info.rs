use super::PidState;

#[cfg(target_os = "macos")]
pub(super) fn process_info(pid: u32) -> Option<PidState> {
    let id = libc::pid_t::try_from(pid).ok().filter(|&p| p > 0)?;
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = std::mem::size_of_val(&info) as libc::c_int;
    // SAFETY: the buffer is writable and sized for the requested BSD structure.
    let read = unsafe { libc::proc_pidinfo(id, libc::PROC_PIDTBSDINFO, 1, info.as_mut_ptr().cast(), size) };
    if read != size {
        return None;
    }
    // SAFETY: proc_pidinfo returned a full proc_bsdinfo.
    let info = unsafe { info.assume_init() };
    if info.pbi_pid != pid {
        return None;
    }
    if info.pbi_status == libc::SZOMB {
        return Some(PidState::Zombie);
    }
    let start = info.pbi_start_tvsec.checked_mul(1_000_000)?.checked_add(info.pbi_start_tvusec)?;
    Some(PidState::Alive(Some(start)))
}

#[cfg(target_os = "linux")]
pub(super) fn process_info(pid: u32) -> Option<PidState> {
    let stat = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    super::parse_proc_stat(&stat, pid)
}
