use super::job::Job;
use super::resume_threads::resume_threads;
use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};
use std::ptr;
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};
use windows_sys::Win32::System::Threading::CREATE_SUSPENDED;

impl Job {
    pub(crate) fn start(command: &mut Command) -> io::Result<(Child, Job)> {
        command.creation_flags(CREATE_SUSPENDED);
        let mut child = command.spawn()?;
        match job_for(&child) {
            Ok(job) => Ok((child, job)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                Err(error)
            }
        }
    }
}

fn job_for(child: &Child) -> io::Result<Job> {
    // SAFETY: both arguments may be null (default security, no name); the handle returned, if any, is owned by the
    // Job made from it at once.
    let handle = unsafe { CreateJobObjectW(ptr::null(), ptr::null()) };
    if handle.is_null() {
        return Err(io::Error::last_os_error());
    }
    let job = Job(handle);
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // SAFETY: `job.0` is the open job handle; the pointer and length describe `limits`, a live value of the structure
    // this information class reads, and the call only reads it.
    let set = unsafe {
        SetInformationJobObject(
            job.0,
            JobObjectExtendedLimitInformation,
            ptr::from_ref(&limits).cast::<c_void>(),
            size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    if set == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `job.0` is the open job handle and the process handle is `child`'s own, open while `child` lives, which
    // it does for the whole call.
    if unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle()) } == 0 {
        return Err(io::Error::last_os_error());
    }
    resume_threads(child.id())?;
    Ok(job)
}
