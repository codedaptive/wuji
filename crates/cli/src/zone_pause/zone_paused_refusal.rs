//! zone_paused_refusal: the refusal of a verb whose op would move zone/<z> while the zone is paused (SPEC-cli 06).

use std::path::Path;

use crate::report::{ExitCode, OutValue, Report};

/// Exit Refused, outcome "zone-paused", owner the zone's coordinator, under `verb`: the line naming the zone and its
/// paused `folder`, then the verb's own `nothing` line; `next` as the caller gives it; the JSON member paused_folder.
pub(crate) fn zone_paused_refusal(verb: &str, zone: &str, folder: &Path, nothing: &str, next: &str) -> Report {
    let folder = folder.display().to_string();
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "zone-paused".to_string(),
        lines: vec![
            format!("zone {zone} is paused in {folder}: after-publish left its replay onto origin conflicted"),
            nothing.to_string(),
        ],
        owner: Some("the zone's coordinator".to_string()),
        next: next.to_string(),
        fields: vec![("paused_folder".to_string(), OutValue::Text(folder))],
    }
}
