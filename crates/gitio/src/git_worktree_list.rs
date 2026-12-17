//! Git::worktree_list: the repository's worktrees. It asks ccvcslib's question 38 (`sibling_working_copies`) in the
//! repository, reads the admin folders under `<common>/worktrees/` (ccvcslib has no store-side answer), derives each
//! entry's flags and admin folder (worktrees_from_siblings, admin_dir_of), then answers each path on Windows in
//! Windows' form (windows_form). tests/typed/worktrees.rs covers the reads from disk: worktrees recorded with an
//! absolute gitdir and with a relative one, and one whose folder is gone, each with its admin folder.
//! realpath_forgiving, which resolves the relative gitdir, has its own test: tests/typed/realpath_forgiving.rs.

use crate::git_error_from_vcs_error::git_error_from_vcs_error;
use crate::admin_dir_of::admin_dir_of;
use crate::realpath_forgiving::realpath_forgiving;
use crate::windows_form::windows_form;
use crate::worktrees_from_siblings::worktrees_from_siblings;
use crate::{Git, GitError, Worktree};
use ccvcslib::{GitVcs, Vcs};
use std::fs;
use std::path::{Path, PathBuf};

impl Git {
    /// Every worktree of the repository, the main one first, as git lists them. `prunable` is the folder gone from
    /// disk, judged on the path git printed; on Windows the answered path has a backslash for each forward slash.
    /// `admin_dir` is the folder under `<common>/worktrees/` whose `gitdir` file, less its `/.git`, is that printed
    /// path's text exactly: an absolute gitdir as written, a relative one as git resolves it (admin_dir_of,
    /// realpath_forgiving); answered whether or not the worktree's folder is there, None for the main working copy,
    /// and on Windows in Windows' form too.
    /// ccvcslib reads git's list as lossy UTF-8 lines, so two paths come back as other paths, reported
    /// prunable unless a folder of the changed name exists: a path that is not UTF-8 has each invalid byte run
    /// replaced by U+FFFD; a path holding a line break (git prints it unquoted) is cut at the first break, and the
    /// rest is a line of its own, ignored unless it reads as one of git's (`worktree <path>`, `HEAD <id>`,
    /// `branch <ref>`, `bare`).
    pub fn worktree_list(&self) -> Result<Vec<Worktree>, GitError> {
        let dirs = admin_dirs(&self.common_dir()?.join("worktrees"));
        worktrees_from_siblings(
            GitVcs::default()
                .sibling_working_copies(&self.repo)
                .map_err(git_error_from_vcs_error)?, Path::exists, |root| {
            admin_dir_of(root, &dirs, realpath_forgiving)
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
