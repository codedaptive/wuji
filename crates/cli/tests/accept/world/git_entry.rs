use std::path::{Path, PathBuf};

pub(super) fn git_entry(entries: &[PathBuf], executable: impl Fn(&Path, &str) -> bool) -> Option<&PathBuf> {
    entries.iter().find(|entry| executable(entry, "git"))
}
