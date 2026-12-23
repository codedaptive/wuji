use std::io;

#[cfg(unix)]
use super::peek_exit_call::peek_exit_call;

#[cfg(unix)]
#[repr(C, align(8))]
struct SigInfoBuf([i32; 64]);

#[cfg(unix)]
extern "C" {
    fn waitid(idtype: u32, id: u32, infop: *mut SigInfoBuf, options: i32) -> i32;
}

#[cfg(unix)]
pub(crate) fn peek_leader_exit(leader_pid: u32) -> io::Result<Option<bool>> {
    let Some(args) = peek_exit_call(std::env::consts::OS) else {
        return Ok(None);
    };
    let mut info = SigInfoBuf([0; 64]);
    loop {
        // SAFETY: `info` is a live, writable buffer larger than siginfo_t and aligned for it; waitid writes only there.
        if unsafe { waitid(args.idtype, leader_pid, &mut info, args.options) } == 0 {
            return Ok(Some(info.0[0] != 0));
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

#[cfg(not(unix))]
pub(crate) fn peek_leader_exit(_leader_pid: u32) -> io::Result<Option<bool>> {
    Ok(None)
}
