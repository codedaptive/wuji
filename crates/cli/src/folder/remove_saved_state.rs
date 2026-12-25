use std::path::{Path, PathBuf};

use gitio::Git;
use snapshot::folder_saved_state;
use wuji_system::System;
use wuji_types::{FolderKind, SnapshotTarget};

use super::{branch_tip_tree, saved_state_failure};
use verbs::config::SnapshotSettings;
use verbs::report::Report;
use crate::save::request_of_target;
use crate::status::is_saved;

const VERB: &str = "folder";

pub fn remove_saved_state(
    git: &Git,
    folder: &Path,
    target: Option<&SnapshotTarget>,
    kind: FolderKind,
    present: bool,
    settings: &SnapshotSettings,
) -> Result<(bool, Vec<PathBuf>), Report> {
    let Some(target) = target.filter(|_| present) else {
        return Ok((true, Vec::new()));
    };
    let (zone, request, _) = request_of_target(target, VERB)?;
    let tip_tree = branch_tip_tree(git, zone, request, kind, VERB)?;
    let state = folder_saved_state(&Git::new(folder), &System, target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| saved_state_failure(target, error))?;
    Ok((is_saved(&state.tree, &tip_tree), state.refused.into_iter().map(|file| file.path).collect()))
}
