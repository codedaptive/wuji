//! remove_target: the worktree entry and folder record `ccwuji folder remove` acts on, found from the repository's
//! worktree list, so a folder whose files are gone or out of reach is still found (SPEC-cli 05, SPEC-folders
//! WO-folders-8: the record is at the entry's admin_dir).
//! No sibling test: it runs git and reads paths and the record from disk, and holds no decision of its own. The
//! integration tests crates/cli/tests/folder_runs/run_folder_remove_tests.rs cover it through the binary: a present
//! request, attempt and zone folder found; a request folder deleted by hand found (gone); one under a parent that
//! refuses reading found (unreachable).

use std::path::Path;

use folders::make::read_folder_record;
use folders::FolderRecord;
use gitio::{realpath_forgiving, Git, Worktree};

use super::folder_error_report;
use crate::report::Report;

/// `git` runs in the store of the repository the verb runs in. The root looked up is the top of the worktree at
/// `path` when `path` is a directory git finds a worktree at (a path inside a present folder), else `path` itself
/// (a folder that is gone or cannot be reached). The entry is the one in git's worktree list whose path,
/// real-pathed as git reads a relative gitdir (gitio's realpath_forgiving), equals that root real-pathed the same
/// way. No entry is `not_a_folder(path, "git finds no worktree there")`; an entry with no admin_dir (the main working
/// copy) or no record there, `not_a_folder(its path, "the worktree has no Wuji record")`; a record that cannot be
/// read, folder_error_report's for "remove". A worktree list git cannot give is `not_a_folder(path, git's error)`.
pub fn remove_target(
    git: &Git,
    path: &Path,
    not_a_folder: fn(&Path, &str) -> Report,
) -> Result<(Worktree, FolderRecord), Report> {
    // Only a directory that answers is asked for its top: git run at a missing path must never find the checkout
    // around it.
    let root = if path.is_dir() {
        Git::new(path).toplevel().unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    };
    let wanted = realpath_forgiving(&root);
    let entry = git
        .worktree_list()
        .map_err(|error| not_a_folder(path, &error.to_string()))?
        .into_iter()
        .filter(|entry| !entry.bare)
        // Both sides through realpath_forgiving: one form whichever still exists (git lists real paths, macOS /var
        // is /private/var; a gone folder resolves only up to its nearest ancestor that answers).
        .find(|entry| realpath_forgiving(&entry.path) == wanted)
        .ok_or_else(|| not_a_folder(path, "git finds no worktree there"))?;
    let no_record = |entry: &Worktree| not_a_folder(&entry.path, "the worktree has no Wuji record");
    let Some(admin_dir) = entry.admin_dir.clone() else {
        return Err(no_record(&entry));
    };
    match read_folder_record(&admin_dir) {
        Ok(Some(record)) => Ok((entry, record)),
        Ok(None) => Err(no_record(&entry)),
        Err(error) => Err(folder_error_report("remove", &error)),
    }
}
