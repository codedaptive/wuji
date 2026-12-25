use crate::admin_dir_of::admin_dir_of;
use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::windows_form::windows_form;
use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::fs;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, Worktree, realpath_forgiving};

impl Git {
    pub fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        let dirs = admin_dirs(&self.common_dir()?.join("worktrees"));
        worktrees_from_siblings(
            GitVcs::default()
                .sibling_working_copies(&self.repo)
                .map_err(git_error_from_vcs_error)?, Path::exists, |root| {
            admin_dir_of(root, &dirs, |path| realpath_forgiving(path, |prefix| fs::canonicalize(prefix)))
        })
        .map(|worktrees| {
            worktrees
                .into_iter()
                .map(|w| Worktree { path: windows_form(w.path), admin_dir: w.admin_dir.map(windows_form), ..w })
                .collect()
        })
    }
}

/// Each folder in `worktrees` with its `gitdir` text, read as lossy UTF-8 as ccvcslib reads git's list. A missing
/// `worktrees` folder, an unreadable entry, or an entry whose `gitdir` cannot be read names no worktree.
fn admin_dirs(worktrees: &Path) -> Vec<(PathBuf, String)> {
    let Ok(entries) = fs::read_dir(worktrees) else { return Vec::new() };
    entries
        .flatten()
        .filter_map(|entry| {
            let gitdir = fs::read(entry.path().join("gitdir")).ok()?;
            Some((entry.path(), String::from_utf8_lossy(&gitdir).into_owned()))
        })
        .collect()
}
