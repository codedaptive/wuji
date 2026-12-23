use super::job::Job;
use windows_sys::Win32::System::JobObjects::TerminateJobObject;

const ENDED_CODE: u32 = 1;

impl Job {
    pub(crate) fn terminate(&self) {
        // SAFETY: `self.0` is the open job handle; the call takes it and an exit code and touches no memory of ours.
        unsafe { TerminateJobObject(self.0, ENDED_CODE) };
    }
}
