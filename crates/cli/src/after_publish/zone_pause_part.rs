//! zone_pause_part: the part of after-publish's next for a zone that is paused or left in place (SPEC-cli 06).

use super::ZonePauseOutcome;

/// Found or Paused: `ccwuji resolve in <folder>`. NoFolder: `ccwuji folder zone <z> <path>, then ccwuji after-publish
/// --move <z>`. NotAtTip: `ccwuji folder refresh <folder>, then ccwuji after-publish --move <z>`. NotPaused: `fix why
/// zone <z> was not paused, then ccwuji after-publish --move <z>`.
pub fn zone_pause_part(zone: &str, pause: &ZonePauseOutcome) -> String {
    match pause {
        ZonePauseOutcome::Found { folder, .. } | ZonePauseOutcome::Paused { folder, .. } => {
            format!("ccwuji resolve in {}", folder.display())
        }
        ZonePauseOutcome::NoFolder => {
            format!("ccwuji folder zone {zone} <path>, then ccwuji after-publish --move {zone}")
        }
        ZonePauseOutcome::NotAtTip { folder } => {
            format!("ccwuji folder refresh {}, then ccwuji after-publish --move {zone}", folder.display())
        }
        ZonePauseOutcome::NotPaused { .. } => {
            format!("fix why zone {zone} was not paused, then ccwuji after-publish --move {zone}")
        }
    }
}
