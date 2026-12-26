use std::ffi::OsString;
use std::path::PathBuf;

use super::executable;
use super::lacks_beside::lacks_beside;
use super::standalone_git::standalone_git;

pub fn standalone_lacks(env: &dyn Fn(&str) -> Option<OsString>) -> Option<String> {
    let entries: Vec<PathBuf> = std::env::split_paths(&env("PATH")?).collect();
    let git = standalone_git(&entries).ok()?;
    lacks_beside(&git, executable)
}
