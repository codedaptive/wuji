use std::fs;
use std::io;
use std::path::PathBuf;

use super::executable;
use super::without_verbatim::without_verbatim;

pub fn standalone_git(entries: &[PathBuf]) -> io::Result<PathBuf> {
    let git = entries.iter().find(|entry| executable(entry, "git"))
        .and_then(|entry| ["git", "git.exe"].map(|name| entry.join(name)).into_iter().find(|file| file.is_file()))
        .ok_or_else(|| io::Error::other("git is not on PATH"))?;
    Ok(without_verbatim(&fs::canonicalize(git)?))
}
