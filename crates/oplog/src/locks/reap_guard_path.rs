use std::ffi::OsString;
use std::path::{Path, PathBuf};
use wuji_types::LockRecord;

pub(super) fn reap_guard_path(guard_path: &Path, holder: &LockRecord) -> PathBuf {
    let mut reap = OsString::from(guard_path.as_os_str());
    reap.push(format!(".reap-{}-{}", holder.pid, holder.since));
    PathBuf::from(reap)
}
