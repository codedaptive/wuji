//! zone_pause_part: the part of after-publish's next for a zone that is paused or left in place (SPEC-cli 06).

use super::ZonePauseOutcome;
use crate::zone_pause::resolve_in_next;

/// Found or Paused: resolve_in_next of the folder. NoFolder: `ccwuji folder zone <z> <path> --actor <name>, then
/// ccwuji after-publish --move <z> --actor <name>`. NotAtTip: `ccwuji folder refresh <folder> --actor <name>, then
/// ccwuji after-publish --move <z> --actor <name>`. NotPaused: `fix why zone <z> was not paused, then ccwuji
/// after-publish --move <z> --actor <name>`. Each verb named requires --actor, so each carries the placeholder.
pub fn zone_pause_part(zone: &str, pause: &ZonePauseOutcome) -> String {
    match pause {
        ZonePauseOutcome::Found { folder, .. } | ZonePauseOutcome::Paused { folder, .. } => {
            resolve_in_next(folder)
        }
        ZonePauseOutcome::NoFolder => {
            format!("ccwuji folder zone {zone} <path> --actor <name>, then {}", move_next(zone))
        }
        ZonePauseOutcome::NotAtTip { folder } => {
            format!("ccwuji folder refresh {} --actor <name>, then {}", folder.display(), move_next(zone))
        }
        ZonePauseOutcome::NotPaused { .. } => {
            format!("fix why zone {zone} was not paused, then {}", move_next(zone))
        }
    }
}

/// The after-publish move of `zone` every left-in-place next ends with.
fn move_next(zone: &str) -> String {
    format!("ccwuji after-publish --move {zone} --actor <name>")
}
