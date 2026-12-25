use std::path::Path;

use folders::make::read_folder_record;
use gitio::Git;
use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_system::System;
use wuji_types::{FolderError, FolderRecord, Worktree};

use super::folder_error_report;
use verbs::report::Report;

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
    let wanted = System.realpath_forgiving(&root);
    let entry = git
        .worktree_list()
        .map_err(|error| folder_error_report("remove", &FolderError::Git(error)))?
        .into_iter()
        .filter(|entry| !entry.bare)
        .find(|entry| System.realpath_forgiving(&entry.path) == wanted)
        .ok_or_else(|| not_a_folder(path, "git finds no worktree there"))?;
    let no_record = |entry: &Worktree| not_a_folder(&entry.path, "the worktree has no Wuji record");
    let Some(admin_dir) = entry.admin_dir.clone() else {
        return Err(no_record(&entry));
    };
    match read_folder_record(&System, &admin_dir) {
        Ok(Some(record)) => Ok((entry, record)),
        Ok(None) => Err(no_record(&entry)),
        Err(error) => Err(folder_error_report("remove", &error)),
    }
}
