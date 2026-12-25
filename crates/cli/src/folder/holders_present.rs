use std::path::PathBuf;

use folders::folder_presence;
use gitio::Git;
use verbs::report::{failure_report, Report};
use wuji_api::GitFolder;
use wuji_system::System;
use wuji_types::Presence;

const VERB: &str = "folder";

pub(crate) fn holders_present(git: &Git, folders: Vec<PathBuf>) -> Result<Vec<(PathBuf, bool)>, Report> {
    let worktrees = git.worktree_list().map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(folders
        .into_iter()
        .map(|path| {
            let entry = worktrees.iter().find(|entry| entry.path == path);
            let present = entry.is_some_and(|entry| matches!(folder_presence(&System, entry), Ok(Presence::Present)));
            (path, present)
        })
        .collect())
}
