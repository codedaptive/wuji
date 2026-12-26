use std::path::{Path, PathBuf};

#[cfg(unix)]
pub fn standalone_path(entries: &[PathBuf], executable: impl Fn(&Path, &str) -> bool) -> Vec<PathBuf> {
    entries.iter().filter(|entry| {
        ["dan", "ccting", "ccjin", "mootx01"].iter().all(|name| !executable(entry, name))
    }).cloned().collect()
}
