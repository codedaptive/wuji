use std::io;
use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::Threading::{OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};

pub(crate) fn resume_threads(pid: u32) -> io::Result<()> {
    // SAFETY: plain flags in; the handle returned, if valid, is closed below.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..THREADENTRY32::default() };
    let mut resumed = 0usize;
    // SAFETY: `snapshot` is the open snapshot handle and `entry` a live THREADENTRY32 with `dwSize` set, which the
    // call fills in.
    let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == pid {
            resumed += usize::from(resume(entry.th32ThreadID));
        }
        // SAFETY: as for Thread32First above; `dwSize` is still set.
        more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    // SAFETY: `snapshot` is open, ours, and not used after this call.
    unsafe { CloseHandle(snapshot) };
    if resumed == 0 {
        return Err(io::Error::other(format!("no thread of process {pid} could be resumed")));
    }
    Ok(())
}

fn resume(id: u32) -> bool {
    // SAFETY: plain integers in; the handle returned, if any, is closed below.
    let thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, id) };
    if thread.is_null() {
        return false;
    }
    // SAFETY: `thread` is the open handle from above, with the suspend-resume right ResumeThread needs.
    let resumed = unsafe { ResumeThread(thread) } != u32::MAX;
    // SAFETY: `thread` is open, ours, and not used after this call.
    unsafe { CloseHandle(thread) };
    resumed
}
