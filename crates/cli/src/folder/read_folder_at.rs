use std::path::{Path, PathBuf};

use gitio::Git;
use verbs::report::{git_folder_gone, Report};
use wuji_api::GitRepo;
use wuji_types::{FolderError, FolderRecord, ListedRecord};

use verbs::folder::folder_error_report;
use crate::read_listed_record;

pub fn read_folder_at(
    path: &Path,
    sub_verb: &str,
    not_a_folder: fn(&Path, &str) -> Report,
) -> Result<(PathBuf, FolderRecord), Report> {
    let git = Git::new(path);
    let folder = git.toplevel().map_err(|error| {
        git_folder_gone("folder", &error, path, Vec::new())
            .or_else(|| git.git_dir(path).err().and_then(|e| git_folder_gone("folder", &e, path, Vec::new())))
            .unwrap_or_else(|| not_a_folder(path, "git finds no worktree there"))
    })?;
    let git_dir = Git::new(&folder).git_dir(&folder).map_err(|error| {
        git_folder_gone("folder", &error, &folder, Vec::new())
            .unwrap_or_else(|| not_a_folder(&folder, &error.to_string()))
    })?;
    match read_listed_record(&git_dir) {
        Ok(Some(ListedRecord::Folder(record))) => Ok((folder, record)),
        Ok(Some(ListedRecord::Checkout(_))) => {
            Err(folder_error_report(sub_verb, &FolderError::CheckoutFolder { path: folder }))
        }
        Ok(None) => Err(not_a_folder(&folder, "the worktree has no Wuji record")),
        Err(error) => Err(folder_error_report(sub_verb, &error)),
    }
}
