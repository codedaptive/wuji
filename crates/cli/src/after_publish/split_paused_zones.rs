//! split_paused_zones: the named zones after-publish may move, and those it leaves out because each is paused in
//! its zone folder (SPEC-cli 06, "A paused zone").
//! No sibling test: it runs git and reads the pause file; the integration test
//! crates/cli/tests/across_kits/zone_pause/after_publish_pause.rs (after_publish_reports_and_preserves_a_paused_zone)
//! covers a paused zone left out and its folder untouched.

use std::path::Path;

use folders::{folder_presence, FolderError, Presence};
use gitio::Git;
use wuji_system::System;

use super::{after_publish_failure, NamedZone, ZonePauseOutcome};
use crate::folder_records::skip_gone_folder;
use crate::report::Report;
use crate::zone_pause::{read_zone_pause, PausedZone};

/// The zones after-publish may move, then the paused ones with their pauses.
type Split = (Vec<NamedZone>, Vec<(String, ZonePauseOutcome)>);

pub(crate) fn split_paused_zones(git: &Git, named: Vec<NamedZone>) -> Result<Split, Report> {
    let mut free = Vec::new();
    let mut paused = Vec::new();
    for zone in named {
        match zone_pause(git, zone.folder.as_deref()).map_err(|why| after_publish_failure(vec![why]))? {
            Some(PausedZone { folder, commit, .. }) => {
                paused.push((zone.zone, ZonePauseOutcome::Found { folder, commit }))
            }
            None => free.push(zone),
        }
    }
    Ok((free, paused))
}

fn zone_pause(git: &Git, folder: Option<&Path>) -> Result<Option<PausedZone>, String> {
    let Some(folder) = folder else { return Ok(None) };
    let read =
        git.git_dir(folder).map(Some).map_err(|_| format!("git could not find the git dir of {}", folder.display()));
    match skip_gone_folder(read, || listed_presence(git, folder))? {
        Some(git_dir) => read_zone_pause(&git_dir, folder),
        None => Ok(None),
    }
}

fn listed_presence(git: &Git, folder: &Path) -> Result<Presence, FolderError> {
    let worktrees = match git.worktree_list() {
        Ok(worktrees) => worktrees,
        Err(error) => return Ok(Presence::Unreachable { why: error.to_string() }),
    };
    match worktrees.iter().find(|worktree| worktree.path == folder) {
        Some(worktree) => folder_presence(git, &System, worktree),
        None if folder.exists() => Ok(Presence::Present),
        None => Err(FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "git no longer lists it as a worktree".into(),
        }),
    }
}
