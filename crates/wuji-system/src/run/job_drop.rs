use super::job::Job;
use windows_sys::Win32::Foundation::CloseHandle;

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: `self.0` is the job handle Job::start opened; this Job owns it alone and it is not used after this
        // call. A failed close leaves nothing to do, so its result is dropped.
        unsafe { CloseHandle(self.0) };
    }
}
