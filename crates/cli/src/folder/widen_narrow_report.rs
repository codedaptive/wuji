//! widen_narrow_report: the report of a `ccwuji folder widen` or `ccwuji folder narrow` that folders answered
//! (SPEC-cli 05; the outcome words follow refresh_report's "refreshed" and "already-refreshed").

use std::path::Path;

use wuji_types::ConeSet;

use verbs::report::{next_word, ExitCode, OutValue, Report};

/// Exit 0 for `sub` "widen" or "narrow" at `folder`. Changed: outcome "widened" or "narrowed", the line
/// "<sub>ed the cone of <folder> to: <paths>"; not changed: outcome "already-widened" or "already-narrowed", the line
/// that the cone already holds what was asked, then "nothing changed". next: after a widen, ccwuji folder narrow
/// takes the cone back, the folder going in as a fill-in word (report::next_word), so the printed next shows it as one
/// shell word and --json shows it raw; after a narrow, "nothing to do". Fields: folder, paths (the cone's paths),
/// changed.
pub fn widen_narrow_report(sub: &str, folder: &Path, cone: &ConeSet) -> Report {
    let shown = folder.display();
    let done = format!("{sub}ed");
    let (outcome, first) = match (cone.changed, sub) {
        (true, _) => (done.clone(), format!("{done} the cone of {shown} to: {}", cone.paths.join(", "))),
        (false, "widen") => (format!("already-{done}"), format!("the cone of {shown} already holds those paths")),
        (false, _) => (format!("already-{done}"), format!("the cone of {shown} is already what its record asks")),
    };
    let lines = match cone.changed {
        true => vec![first],
        false => vec![first, "nothing changed".to_string()],
    };
    let next = match sub {
        "widen" => format!(
            "ccwuji folder narrow {} --actor <name> sets the cone back after the run",
            next_word(&shown.to_string())
        ),
        _ => "nothing to do".to_string(),
    };
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome,
        lines,
        owner: None,
        next,
        fields: vec![
            ("folder".to_string(), OutValue::Text(shown.to_string())),
            ("paths".to_string(), OutValue::Texts(cone.paths.clone())),
            ("changed".to_string(), OutValue::Bool(cone.changed)),
        ],
    }
}
