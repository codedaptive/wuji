//! after_publish_report: the report of an after-publish that land answered, each named zone's move and folder in
//! order, then each zone left out because its join lock is held.

use std::path::PathBuf;

use gitio::Oid;
use land::ZoneMove;
use oplog::LockRecord;

use super::{after_publish_next, zone_held_line, zone_move_lines, AfterPublishArgs, AfterPublishFolder};
use crate::report::{ExitCode, OutValue, Report};
use crate::zone_folder_move::{zone_folder_lines, ZoneFolderOutcome};

const VERB: &str = "after-publish";

/// Lines: per zone in order, zone_move_lines then zone_folder_lines at the zone's tip after land's answer, or for a
/// folder left on a partner merge the one line `left <path>: on a partner merge for a run; ccwuji folder refresh
/// brings it to the tip` (SPEC-cli 06), which changes neither the exit nor the next; then zone_held_line for each
/// `held` zone. Exit Failure ("folder-failed") when any folder failed, else Refused ("folder-not-moved") when any
/// was refused, else Refused ("zone-held") when any zone is held, else Done ("after-published"). The owner unless
/// Done: the zone folders listed, or with only held zones the holders of the join locks listed. next:
/// after_publish_next. Fields: the zones moved, current and conflicted, the requests to rebase, the folders moved,
/// refused and failed, the folders left on a merge (on_merge), and the held zones (held).
pub fn after_publish_report(
    args: &AfterPublishArgs,
    zones: &[(ZoneMove, AfterPublishFolder)],
    held: &[(String, LockRecord)],
) -> Report {
    let folders = |kind: usize| -> Vec<String> {
        zones
            .iter()
            .filter_map(|(_, folder)| folder_field(folder))
            .filter(|(listed, _)| *listed == kind)
            .map(|(_, folder)| folder.display().to_string())
            .collect()
    };
    let (moved, refused, failed, on_merge) = (folders(0), folders(1), folders(2), folders(3));
    let (exit, outcome) = match (failed.is_empty(), refused.is_empty(), held.is_empty()) {
        (false, ..) => (ExitCode::Failure, "folder-failed"),
        (true, false, _) => (ExitCode::Refused, "folder-not-moved"),
        (true, true, false) => (ExitCode::Refused, "zone-held"),
        (true, true, true) => (ExitCode::Done, "after-published"),
    };
    let owner = match outcome {
        "after-published" => None,
        "zone-held" => Some("the holders of the join locks listed".to_string()),
        _ => Some("the zone folders listed".to_string()),
    };
    let named = |kind: usize| -> Vec<String> {
        zones
            .iter()
            .map(|(zone_move, _)| zone_field(zone_move))
            .filter(|(listed, ..)| *listed == kind)
            .map(|(_, zone, _)| zone.clone())
            .collect()
    };
    let rebase: Vec<String> = zones.iter().flat_map(|(zone_move, _)| rebase_names(zone_move)).collect();
    let texts = |name: &str, values: Vec<String>| (name.to_string(), OutValue::Texts(values));
    Report {
        verb: VERB.to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: zones
            .iter()
            .flat_map(|(zone_move, folder)| {
                let (_, zone, tip) = zone_field(zone_move);
                zone_move_lines(zone_move).into_iter().chain(match folder {
                    AfterPublishFolder::Brought(outcome) => zone_folder_lines(zone, tip, outcome),
                    AfterPublishFolder::OnMerge(path) => vec![format!(
                        "left {}: on a partner merge for a run; ccwuji folder refresh brings it to the tip",
                        path.display()
                    )],
                })
            })
            .chain(held.iter().map(|(zone, holder)| zone_held_line(zone, holder)))
            .collect(),
        owner,
        next: after_publish_next(args, zones, &named(2), rebase.is_empty(), !held.is_empty()),
        fields: vec![
            texts("moved", named(0)),
            texts("current", named(1)),
            texts("conflicted", named(2)),
            texts("rebase", rebase),
            texts("folders_moved", moved),
            texts("folders_refused", refused),
            texts("folders_failed", failed),
            texts("on_merge", on_merge),
            texts("held", held.iter().map(|(zone, _)| zone.clone()).collect()),
        ],
    }
}

/// The field a zone is listed under (0 moved, 1 current, 2 conflicted), its name, and its branch's tip after land's
/// answer.
fn zone_field(zone_move: &ZoneMove) -> (usize, &String, &Oid) {
    match zone_move {
        ZoneMove::Moved { zone, new, .. } => (0, zone, new),
        ZoneMove::Current { zone, tip } => (1, zone, tip),
        ZoneMove::Conflicted { zone, tip, .. } => (2, zone, tip),
    }
}

/// The open requests a moved zone rebases; none for a zone whose branch did not move.
fn rebase_names(zone_move: &ZoneMove) -> Vec<String> {
    match zone_move {
        ZoneMove::Moved { rebase, .. } => rebase.iter().map(|request| request.name.clone()).collect(),
        ZoneMove::Current { .. } | ZoneMove::Conflicted { .. } => Vec::new(),
    }
}

/// The folder field a folder is listed under (0 moved, 1 refused, 2 failed, 3 on a merge) with its path; None for
/// no folder or one already at the tip.
fn folder_field(folder: &AfterPublishFolder) -> Option<(usize, &PathBuf)> {
    match folder {
        AfterPublishFolder::OnMerge(path) => Some((3, path)),
        AfterPublishFolder::Brought(ZoneFolderOutcome::NoFolder | ZoneFolderOutcome::AtTip { .. }) => None,
        AfterPublishFolder::Brought(ZoneFolderOutcome::Moved { folder }) => Some((0, folder)),
        AfterPublishFolder::Brought(ZoneFolderOutcome::Refused { folder, .. }) => Some((1, folder)),
        AfterPublishFolder::Brought(ZoneFolderOutcome::Failed { folder, .. }) => Some((2, folder)),
    }
}
