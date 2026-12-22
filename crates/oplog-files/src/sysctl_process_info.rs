use std::mem::{offset_of, size_of, MaybeUninit};

use super::PidState;

#[repr(C)]
struct KinfoProc {
    start_sec: i64,
    start_usec: i32,
    _pad0: i32,
    _vmspace: usize,
    _sigacts: usize,
    _flag: i32,
    stat: i8,
    _pad1: [u8; 3],
    pid: i32,
    _rest: [u8; 648 - 44],
}

const _: () = assert!(size_of::<KinfoProc>() == 648);
const _: () = assert!(offset_of!(KinfoProc, stat) == 36);
const _: () = assert!(offset_of!(KinfoProc, pid) == 40);

pub(super) fn sysctl_process_info(pid: u32) -> Option<PidState> {
    let pid = libc::pid_t::try_from(pid).ok().filter(|&p| p > 0)?;
    let mut mib = [libc::CTL_KERN, libc::KERN_PROC, libc::KERN_PROC_PID, pid];
    let mut info = MaybeUninit::<KinfoProc>::zeroed();
    let mut len = size_of::<KinfoProc>();
    // SAFETY: mib has four entries, the buffer is writable and len holds its size.
    let result = unsafe {
        libc::sysctl(mib.as_mut_ptr(), 4, info.as_mut_ptr().cast(), &mut len, std::ptr::null_mut(), 0)
    };
    if result != 0 || len != size_of::<KinfoProc>() {
        return None;
    }
    // SAFETY: sysctl returned a full record in a zeroed buffer of integer fields.
    let info = unsafe { info.assume_init() };
    if info.pid != pid {
        return None;
    }
    if info.stat == libc::SZOMB as i8 {
        return Some(PidState::Zombie);
    }
    let start = u64::try_from(info.start_sec).ok()?.checked_mul(1_000_000)?
        .checked_add(u64::try_from(info.start_usec).ok()?)?;
    Some(PidState::Alive(Some(start)))
}
