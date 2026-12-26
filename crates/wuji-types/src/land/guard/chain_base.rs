use std::path::{Path, PathBuf};

use crate::{git_reads_absolute, GitError, Worktree};

pub fn chain_base(
    chain: &str,
    toplevel: impl FnOnce() -> Result<PathBuf, GitError>,
    worktree_list: impl FnOnce() -> Result<Vec<Worktree>, GitError>,
    git_dir: impl FnOnce() -> Result<PathBuf, GitError>,
    common_dir: impl FnOnce() -> Result<PathBuf, GitError>,
    realpath: impl Fn(&Path) -> PathBuf,
) -> Result<Option<PathBuf>, GitError> {
    if git_reads_absolute(chain, cfg!(windows)) {
        return Ok(None);
    }
    let no_toplevel = match toplevel() {
        Ok(top) => return Ok(Some(top)),
        Err(error) => error,
    };
    if !worktree_list().is_ok_and(|list| list.first().is_some_and(|main| main.bare)) {
        return Err(no_toplevel);
    }
    let Ok(dir) = git_dir() else {
        return Err(no_toplevel);
    };
    let Ok(common) = common_dir() else {
        return Err(no_toplevel);
    };
    if realpath(&dir) == realpath(&common) {
        Ok(Some(dir))
    } else {
        Err(no_toplevel)
    }
}
