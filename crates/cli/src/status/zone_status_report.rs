//! zone_status_report: `ccwuji status` in a zone folder (SPEC-cli 02): the zone replay paused there, if any.

use crate::report::{ExitCode, OutValue, Report};
use crate::zone_pause::PausedZone;

/// Exit 0 either way, with the member `zone`. Paused: outcome "paused", the line `paused replay of zone <z>:
/// <commit> conflicted replaying onto origin <onto>`, each conflicted file indented, the member `paused` {commit,
/// onto, files} and next `ccwuji resolve --actor <name>` (resolve in a zone folder requires --actor). None: outcome "not-paused", the line `zone folder of zone <z>: no paused
/// replay`, `paused` null and next `nothing to resolve here`.
pub fn zone_status_report(zone: &str, paused: Option<&PausedZone>) -> Report {
    let zone_field = ("zone".to_string(), OutValue::Text(zone.to_string()));
    let Some(paused) = paused else {
        return Report {
            verb: "status".to_string(),
            exit: ExitCode::Done,
            outcome: "not-paused".to_string(),
            lines: vec![format!("zone folder of zone {zone}: no paused replay")],
            owner: None,
            next: "nothing to resolve here".to_string(),
            fields: vec![zone_field, ("paused".to_string(), OutValue::Null)],
        };
    };
    let files: Vec<String> = paused.files.iter().map(|file| file.display().to_string()).collect();
    let mut lines = vec![format!(
        "paused replay of zone {zone}: {} conflicted replaying onto origin {}",
        paused.commit, paused.origin
    )];
    lines.extend(files.iter().map(|file| format!("  {file}")));
    let item = vec![
        ("commit".to_string(), OutValue::Text(paused.commit.to_string())),
        ("onto".to_string(), OutValue::Text(paused.origin.to_string())),
        ("files".to_string(), OutValue::Texts(files)),
    ];
    Report {
        verb: "status".to_string(),
        exit: ExitCode::Done,
        outcome: "paused".to_string(),
        lines,
        owner: None,
        next: "ccwuji resolve --actor <name>".to_string(),
        fields: vec![zone_field, ("paused".to_string(), OutValue::Object(item))],
    }
}
