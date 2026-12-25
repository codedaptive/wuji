use crate::git_common_dir::git_common_dir;
use crate::admin_dir_of::admin_dir_of;
use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::windows_form::windows_form;
use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::Git;
use ccvcslib::{GitVcs, Vcs};
use std::fs;
use std::path::{Path, PathBuf};
use wuji_types::{GitError, Worktree, realpath_forgiving};

pub(crate) fn git_worktree_list(git: &Git) -> Result<Vec<Worktree>, GitError> {
    let dirs = admin_dirs(&git_common_dir(git)?.join("worktrees"));
    worktrees_from_siblings(
        GitVcs::default()
            .sibling_working_copies(&git.repo)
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
