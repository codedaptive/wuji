use std::path::Path;

use crate::report::{ExitCode, OutValue, Report};

pub fn zone_paused_refusal(verb: &str, zone: &str, folder: &Path, nothing: &str, next: &str) -> Report {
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
