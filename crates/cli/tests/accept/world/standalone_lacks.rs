use std::ffi::OsString;
use std::path::PathBuf;

use super::executable;
use super::restricted_tool::restricted_tool;
use super::standalone_git::standalone_git;

pub fn standalone_lacks(env: &dyn Fn(&str) -> Option<OsString>) -> Option<String> {
    let entries: Vec<PathBuf> = std::env::split_paths(&env("PATH")?).collect();
    let git = standalone_git(&entries).ok()?;
    let folder = git.parent()?;
    restricted_tool(folder, executable).map(|tool| format!(
        "git's folder {} holds {tool}, which ACCEPT 06 keeps off the restricted PATH; \
         Windows makes the git symlink only in Developer Mode or with admin rights",
        folder.display(),
    ))
}
