use std::path::{Path, PathBuf};

use crate::{GitError, Worktree};

pub fn chain_base(
    chain: &str,
    toplevel: impl FnOnce() -> Result<PathBuf, GitError>,
    worktree_list: impl FnOnce() -> Result<Vec<Worktree>, GitError>,
    git_dir: impl FnOnce() -> Result<PathBuf, GitError>,
    common_dir: impl FnOnce() -> Result<PathBuf, GitError>,
    realpath: impl Fn(&Path) -> PathBuf,
) -> Result<Option<PathBuf>, GitError> {
    if Path::new(chain).is_absolute() {
        return Ok(None);
    }
    let no_toplevel = match toplevel() {
        Ok(top) => return Ok(Some(top)),
        Err(error) => error,
    };
    if !worktree_list().is_ok_and(|list| list.first().is_some_and(|main| main.bare)) {
        return Err(no_toplevel);
    }
    let dir = git_dir()?;
    let common = common_dir()?;
    if realpath(&dir) == realpath(&common) {
        Ok(Some(dir))
    } else {
        Err(no_toplevel)
    }
}
