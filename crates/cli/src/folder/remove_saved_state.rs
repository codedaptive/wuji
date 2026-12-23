use std::path::{Path, PathBuf};

use folders::FolderKind;
use gitio::Git;
use snapshot::{folder_saved_state, SnapshotTarget};
use wuji_system::System;

use super::{branch_tip_tree, saved_state_failure};
use crate::config::SnapshotSettings;
use crate::report::Report;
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
    let tip_tree = branch_tip_tree(git, &target.zone, &target.request, kind, VERB)?;
    let state = folder_saved_state(&Git::new(folder), &System, target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| saved_state_failure(target, error))?;
    Ok((is_saved(&state.tree, &tip_tree), state.refused.into_iter().map(|file| file.path).collect()))
}
