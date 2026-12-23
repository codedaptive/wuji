use windows_sys::Win32::Foundation::HANDLE;

pub(crate) struct Job(pub(super) HANDLE);
