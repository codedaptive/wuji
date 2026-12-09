//! remove_saved_state: whether a folder `ccwuji folder remove` (plain or --drop) would take away holds unsaved work,
//! and the files the snapshot cap refuses, read as status reads saved (SPEC-cli 05, SPEC-cli 02).
//! No sibling test: it runs git and snapshot; the integration tests crates/cli/tests/folder_runs/
//! run_folder_remove_tests.rs and run_folder_remove_drop_tests.rs cover it through the binary.

use std::path::{Path, PathBuf};

use folders::FolderKind;
use gitio::Git;
use snapshot::{folder_saved_state, SnapshotTarget};

use super::{branch_tip_tree, saved_state_failure};
use crate::config::SnapshotSettings;
use crate::report::Report;
use crate::status::is_saved;

const VERB: &str = "folder";

/// (saved, refused) for the folder at `folder`. With a `target` and `present`: the tree of the folder's progress
/// branch tip (branch_tip_tree for `kind`; a missing branch is its refusal) is read first, then saved is
/// folder_saved_state's tree, built with `settings`' excludes and cap, equal to that tip tree (is_saved), never the
/// snapshot ref's tree, and refused is the files the cap left out; a folder_saved_state error is saved_state_failure's.
/// Otherwise (saved true, nothing refused): a gone folder has no files left to lose, and a folder with no target (a
/// zone folder) is passed through for folders to refuse by its kind.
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
    let state = folder_saved_state(folder, target, &settings.excludes, settings.cap_bytes)
        .map_err(|error| saved_state_failure(target, error))?;
    Ok((is_saved(&state.tree, &tip_tree), state.refused.into_iter().map(|file| file.path).collect()))
}
