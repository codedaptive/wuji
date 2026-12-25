use wuji_system::System;
use std::path::{Path, PathBuf};

use folders::make::read_folder_record;
use gitio::Git;
use wuji_api::GitRepo;
use wuji_types::FolderRecord;

use super::folder_error_report;
use verbs::report::Report;

pub fn read_folder_at(
    path: &Path,
    sub_verb: &str,
    not_a_folder: fn(&Path, &str) -> Report,
) -> Result<(PathBuf, FolderRecord), Report> {
    let folder = Git::new(path).toplevel().map_err(|_| not_a_folder(path, "git finds no worktree there"))?;
    let git_dir = Git::new(&folder).git_dir(&folder).map_err(|error| not_a_folder(&folder, &error.to_string()))?;
    match read_folder_record(&System, &git_dir) {
        Ok(Some(record)) => Ok((folder, record)),
        Ok(None) => Err(not_a_folder(&folder, "the worktree has no Wuji record")),
        Err(error) => Err(folder_error_report(sub_verb, &error)),
    }
}
