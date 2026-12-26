use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::executable;
use super::without_verbatim::without_verbatim;

pub fn standalone_git(entries: &[PathBuf]) -> io::Result<PathBuf> {
    let git = git_entry(entries, executable)
        .and_then(|entry| ["git", "git.exe"].map(|name| entry.join(name)).into_iter().find(|file| file.is_file()))
        .ok_or_else(|| io::Error::other("git is not on PATH"))?;
    Ok(without_verbatim(&fs::canonicalize(git)?))
}

pub(super) fn git_entry(entries: &[PathBuf], executable: impl Fn(&Path, &str) -> bool) -> Option<&PathBuf> {
    entries.iter().find(|entry| executable(entry, "git"))
}
