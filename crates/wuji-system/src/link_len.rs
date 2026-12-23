use std::path::Path;

pub(crate) fn link_len(target: &Path) -> u64 {
    u64::try_from(target.as_os_str().len()).unwrap_or(u64::MAX)
}
