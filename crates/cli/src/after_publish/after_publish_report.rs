//! after_publish_report: the report of an after-publish that land answered, each named zone's move, pause and
//! folder in order, then each zone left out because its join lock is held or because it is paused.

use std::path::PathBuf;

use gitio::Oid;
use land::ZoneMove;
use oplog::LockRecord;

use super::{
    after_publish_next, paused_field, paused_zone_line, zone_held_line, zone_left_lines, AfterPublishArgs,
    ZonePauseOutcome,
};
use crate::report::{ExitCode, OutValue, Report};
use crate::zone_folder_move::{followed_folder_note, zone_folder_lines, FollowedFolder, ZoneFolderOutcome};

const VERB: &str = "after-publish";

/// Lines: per zone in order, zone_left_lines (with its entry in `pauses`) then zone_folder_lines at the zone's tip after land's answer, or for a
/// folder left on a partner merge followed_folder_note's one line `left <path>: on a partner merge for a run; ccwuji
/// folder refresh brings it to the tip` (SPEC-cli 06), which changes neither the exit nor the next; then zone_held_line
/// for each `held` zone, then paused_zone_line for each zone Found paused. Exit Failure ("folder-failed") when any
/// folder failed, else Failure ("pause-failed") when any pause is NotPaused, else Refused ("folder-not-moved") when
/// any was refused, else Refused ("zone-held") when any zone is held, else Done ("after-published"). The owner: the
/// zone folders listed; with only held zones the holders of the join locks listed; for pause-failed, or Done with any
/// zone Found or Paused, the zone's coordinator; else none. next: after_publish_next. Fields: the zones moved,
/// current and conflicted, the requests to rebase, the folders moved, refused and failed, the folders left on a merge
/// (on_merge), the held zones (held), and paused_field.
pub fn after_publish_report(
    args: &AfterPublishArgs,
    zones: &[(ZoneMove, FollowedFolder)],
    held: &[(String, LockRecord)],
    pauses: &[(String, ZonePauseOutcome)],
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
    let pause_failed = pauses.iter().any(|(_, pause)| matches!(pause, ZonePauseOutcome::NotPaused { .. }));
    let any_paused = pauses
        .iter()
        .any(|(_, pause)| matches!(pause, ZonePauseOutcome::Found { .. } | ZonePauseOutcome::Paused { .. }));
    let (exit, outcome) = match (failed.is_empty(), pause_failed, refused.is_empty(), held.is_empty()) {
        (false, ..) => (ExitCode::Failure, "folder-failed"),
        (true, true, ..) => (ExitCode::Failure, "pause-failed"),
        (true, false, false, _) => (ExitCode::Refused, "folder-not-moved"),
        (true, false, true, false) => (ExitCode::Refused, "zone-held"),
        (true, false, true, true) => (ExitCode::Done, "after-published"),
    };
    let owner = match outcome {
        "after-published" if !any_paused => None,
        "after-published" | "pause-failed" => Some("the zone's coordinator".to_string()),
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
                zone_left_lines(zone_move, pauses).into_iter().chain(match folder {
                    FollowedFolder::Brought(outcome) => zone_folder_lines(zone, tip, outcome),
                    FollowedFolder::OnMerge(_) => {
                        followed_folder_note(zone, &Ok(folder.clone())).into_iter().map(|(line, _)| line).collect()
                    }
                })
            })
            .chain(held.iter().map(|(zone, holder)| zone_held_line(zone, holder)))
            .chain(pauses.iter().filter_map(|(zone, pause)| match pause {
                ZonePauseOutcome::Found { folder, .. } => Some(paused_zone_line(zone, folder)),
                _ => None,
            }))
            .collect(),
        owner,
        next: after_publish_next(args, zones, pauses, rebase.is_empty(), !held.is_empty()),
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
            ("paused".to_string(), paused_field(pauses)),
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
fn folder_field(folder: &FollowedFolder) -> Option<(usize, &PathBuf)> {
    match folder {
        FollowedFolder::OnMerge(path) => Some((3, path)),
        FollowedFolder::Brought(ZoneFolderOutcome::NoFolder | ZoneFolderOutcome::AtTip { .. }) => None,
        FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder }) => Some((0, folder)),
        FollowedFolder::Brought(ZoneFolderOutcome::Refused { folder, .. }) => Some((1, folder)),
        FollowedFolder::Brought(ZoneFolderOutcome::Failed { folder, .. }) => Some((2, folder)),
    }
}
