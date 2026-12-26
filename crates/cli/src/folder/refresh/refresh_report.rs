//! The report of a `ccwuji folder refresh` that set the zone folder's paths and moved it to its zone branch's tip, or
//! with `--with` to a partner merge (zone_folder_move's move_zone_folder).

use std::path::Path;

use wuji_types::Oid;

use verbs::report::{next_word, ExitCode, OutValue, Report};
use verbs::zone_folder_move::{folder_part, zone_folder_lines, ZoneFolderOutcome, FOLDER_PARTS};

use crate::folder::zone_paths_line;

pub fn refresh_report(
    zone: &str,
    folder: &Path,
    tip: &Oid,
    paths: &[String],
    paths_changed: bool,
    outcome: &ZoneFolderOutcome,
    with: &[String],
) -> Report {
    let shown = folder.display();
    let first = zone_paths_line(zone, folder, paths, paths_changed);
    let (exit, word) = match outcome {
        ZoneFolderOutcome::Failed { .. } | ZoneFolderOutcome::NoFolder => (ExitCode::Failure, "folder-failed"),
        ZoneFolderOutcome::Refused { .. } => (ExitCode::Refused, "folder-not-moved"),
        ZoneFolderOutcome::AtTip { .. } if !paths_changed => (ExitCode::Done, "already-refreshed"),
        ZoneFolderOutcome::AtTip { .. } | ZoneFolderOutcome::Moved { .. } => (ExitCode::Done, "refreshed"),
    };
    let with: String = with.iter().map(|partner| format!(" --with {}", next_word(partner))).collect();
    let repeat = format!(
        "repeat the same command: ccwuji folder refresh {}{with} --actor <name>",
        next_word(&shown.to_string())
    );
    let next = match (folder_part(outcome), exit) {
        (Some(part), _) => format!("{}; then {repeat}", FOLDER_PARTS[part]),
        (None, ExitCode::Done) => "nothing to do".to_string(),
        (None, _) => repeat,
    };
    Report {
        verb: "folder".to_string(),
        exit,
        outcome: word.to_string(),
        lines: std::iter::once(first).chain(zone_folder_lines(zone, tip, outcome)).collect(),
        owner: (exit != ExitCode::Done).then(|| format!("the zone folder {shown}")),
        next,
        fields: vec![
            ("folder".to_string(), OutValue::Text(shown.to_string())),
            ("zone".to_string(), OutValue::Text(zone.to_string())),
            ("tip".to_string(), OutValue::Text(tip.to_string())),
            ("paths".to_string(), OutValue::Texts(paths.to_vec())),
            ("paths_changed".to_string(), OutValue::Bool(paths_changed)),
            ("moved".to_string(), OutValue::Bool(matches!(outcome, ZoneFolderOutcome::Moved { .. }))),
        ],
    }
}
