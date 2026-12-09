//! after_publish_next: the next step of an after-publish that land answered, from the folders, the conflicted
//! zones, the requests to rebase and the zones left out for a held join lock. after_publish_report_tests covers it
//! through after_publish_report.

use land::ZoneMove;

use super::{repeat_command, AfterPublishArgs, AfterPublishFolder};
use crate::zone_folder_move::{folder_part, FOLDER_PARTS};

/// The folder parts that apply in FOLDER_PARTS order, then the conflicted zones' part, joined "; " and followed by
/// `then repeat the same command: <repeat_command>`. With no part: with any zone held, `repeat the same command:
/// <repeat_command>` alone; else a join when any request rebases (`no_rebase` false), else nothing to do.
pub fn after_publish_next(
    args: &AfterPublishArgs,
    zones: &[(ZoneMove, AfterPublishFolder)],
    conflicted: &[String],
    no_rebase: bool,
    any_held: bool,
) -> String {
    let applies: Vec<usize> = zones
        .iter()
        .filter_map(|(_, folder)| match folder {
            AfterPublishFolder::Brought(outcome) => folder_part(outcome),
            AfterPublishFolder::OnMerge(_) => None,
        })
        .collect();
    let mut parts: Vec<String> = FOLDER_PARTS
        .iter()
        .enumerate()
        .filter(|(part, _)| applies.contains(part))
        .map(|(_, text)| text.to_string())
        .collect();
    if !conflicted.is_empty() {
        let zones = conflicted.join(", ");
        parts.push(format!("zone {zones} conflicts with origin: its coordinator resolves the conflict"));
    }
    match (parts.is_empty(), any_held, no_rebase) {
        (false, ..) => format!("{}; then repeat the same command: {}", parts.join("; "), repeat_command(args)),
        (true, true, _) => format!("repeat the same command: {}", repeat_command(args)),
        (true, false, false) => "run ccwuji join in the folder of each request listed".to_string(),
        (true, false, true) => "nothing to do".to_string(),
    }
}
