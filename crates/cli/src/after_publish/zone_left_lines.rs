//! zone_left_lines: one zone's lines in after-publish's report, with its pause when land left it in place
//! (SPEC-cli 06).

use wuji_types::ZoneMove;

use super::{zone_move_lines, ZonePauseOutcome};

/// For a ZoneMove::Conflicted whose entry in `pauses` is Paused: `zone <z> left in place: its replay onto origin
/// conflicted at <commit>; paused in <folder>`, then each conflicted file. NotPaused: zone_move_lines, then `zone <z>
/// not paused: <why>`. Any other zone move or pause: zone_move_lines alone.
pub fn zone_left_lines(zone_move: &ZoneMove, pauses: &[(String, ZonePauseOutcome)]) -> Vec<String> {
    let ZoneMove::Conflicted { zone, commit, files, .. } = zone_move else { return zone_move_lines(zone_move) };
    match pauses.iter().find(|(paused, _)| paused == zone).map(|(_, pause)| pause) {
        Some(ZonePauseOutcome::Paused { folder, .. }) => std::iter::once(format!(
            "zone {zone} left in place: its replay onto origin conflicted at {commit}; paused in {}",
            folder.display()
        ))
        .chain(files.iter().map(|file| file.display().to_string()))
        .collect(),
        Some(ZonePauseOutcome::NotPaused { why }) => {
            zone_move_lines(zone_move).into_iter().chain([format!("zone {zone} not paused: {why}")]).collect()
        }
        _ => zone_move_lines(zone_move),
    }
}
