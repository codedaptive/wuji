//! after_publish_next: the next step of an after-publish that land answered, from the folders, the paused and
//! left-in-place zones, the requests to rebase and the zones left out for a held join lock.
//! after_publish_report_tests covers it through after_publish_report.

use wuji_types::ZoneMove;

use super::{repeat_command, zone_pause_part, AfterPublishArgs, ZonePauseOutcome};
use verbs::zone_folder_move::{folder_part, FollowedFolder, FOLDER_PARTS};

/// The folder parts that apply in FOLDER_PARTS order, then zone_pause_part for each of `pauses` in order, joined
/// "; ". A folder part or a held zone adds `; then repeat the same command: <repeat_command>`; with no part at all,
/// a held zone makes it `repeat the same command: <repeat_command>` alone. A zone's part carries its own command, so
/// with only zone parts there is no repeat. With no part and no zone held: a join when any request rebases
/// (`no_rebase` false), else nothing to do.
pub fn after_publish_next(
    args: &AfterPublishArgs,
    zones: &[(ZoneMove, FollowedFolder)],
    pauses: &[(String, ZonePauseOutcome)],
    no_rebase: bool,
    any_held: bool,
) -> String {
    let applies: Vec<usize> = zones
        .iter()
        .filter_map(|(_, folder)| match folder {
            FollowedFolder::Brought(outcome) => folder_part(outcome),
            FollowedFolder::OnMerge(_) => None,
        })
        .collect();
    let mut parts: Vec<String> = FOLDER_PARTS
        .iter()
        .enumerate()
        .filter(|(part, _)| applies.contains(part))
        .map(|(_, text)| text.to_string())
        .collect();
    let repeat = !parts.is_empty() || any_held;
    parts.extend(pauses.iter().map(|(zone, pause)| zone_pause_part(zone, pause)));
    match (parts.is_empty(), repeat, no_rebase) {
        (false, true, _) => format!("{}; then repeat the same command: {}", parts.join("; "), repeat_command(args)),
        (false, false, _) => parts.join("; "),
        (true, true, _) => format!("repeat the same command: {}", repeat_command(args)),
        (true, false, false) => "run ccwuji join in the folder of each request listed".to_string(),
        (true, false, true) => "nothing to do".to_string(),
    }
}
