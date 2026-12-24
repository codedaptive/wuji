use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::path_entries;

pub fn first_on_path(name: &str, path: Option<&OsStr>, cwd: &Path) -> Option<PathBuf> {
    path_entries(path, cwd).into_iter().find_map(|entry| found_in(&entry, name))
}

#[cfg(unix)]
fn found_in(entry: &Path, name: &str) -> Option<PathBuf> {
    use wuji_api::FileSystem;
    use wuji_system::System;
    let candidate = entry.join(name);
    System.runnable(&candidate).then_some(candidate)
}

#[cfg(windows)]
fn found_in(entry: &Path, name: &str) -> Option<PathBuf> {
    use super::pathext_candidates;
    use std::fs;
    pathext_candidates(name, std::env::var_os("PATHEXT").as_deref())
        .into_iter()
        .map(|candidate| entry.join(candidate))
        .find(|candidate| fs::metadata(candidate).is_ok_and(|meta| meta.is_file()))
}
