//! remove_target: the worktree entry and folder record `ccwuji folder remove` acts on, found from the repository's
//! worktree list, so a folder whose files are gone or out of reach is still found (SPEC-cli 05, SPEC-folders
//! WO-folders-8: the record is at the entry's admin_dir).
//! No sibling test: it runs git and reads paths and the record from disk, and holds no decision of its own. The
//! integration tests crates/cli/tests/folder_runs/run_folder_remove_tests.rs cover it through the binary: a present
//! request, attempt and zone folder found; a request folder deleted by hand found (gone); one under a parent that
//! refuses reading found (unreachable).

use std::path::Path;

use folders::make::read_folder_record;
use folders::{FolderError, FolderRecord};
use gitio::{realpath_forgiving, Git, Worktree};

use super::folder_error_report;
use crate::report::Report;

pub fn remove_target(
    git: &Git,
    path: &Path,
    not_a_folder: fn(&Path, &str) -> Report,
) -> Result<(Worktree, FolderRecord), Report> {
    let root = if path.is_dir() {
        Git::new(path).toplevel().unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    };
    let wanted = realpath_forgiving(&root);
    let entry = git
        .worktree_list()
        .map_err(|error| folder_error_report("remove", &FolderError::Git(error)))?
        .into_iter()
        .filter(|entry| !entry.bare)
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
