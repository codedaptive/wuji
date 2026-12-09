//! The report of a `ccwuji folder remove <path> --drop` refused because other request folders hold the request as a
//! partner (folders' Dropped::PartnerOf; SPEC-cli 05).

use std::path::PathBuf;

use crate::report::{ExitCode, OutValue, Report};

/// Exit 3, outcome "refused". Lines: `moved` first when given (a snapshot the drop took before it was refused), then
/// `<zone>/<request> is a partner of <holder>` for each of `holders` (its path, and whether it is present), then
/// "nothing changed", or "nothing else changed" after `moved`. Field partner_of: the holders' paths. Next, per holder
/// joined by "; ": release it or drop it when present, drop it when gone; then "then repeat this drop".
pub fn partner_of_report(zone: &str, request: &str, holders: &[(PathBuf, bool)], moved: Option<&str>) -> Report {
    let mut lines: Vec<String> = moved.map(str::to_string).into_iter().collect();
    lines.extend(holders.iter().map(|(path, _)| format!("{zone}/{request} is a partner of {}", path.display())));
    lines.push(if moved.is_some() { "nothing else changed" } else { "nothing changed" }.to_string());
    let steps: Vec<String> = holders
        .iter()
        .map(|(path, present)| {
            let drop = format!("ccwuji folder remove {} --drop --actor <name>", path.display());
            if *present {
                format!("ccwuji folder release {} --actor <name> or {drop}", path.display())
            } else {
                drop
            }
        })
        .collect();
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: None,
        next: format!("{}; then repeat this drop", steps.join("; ")),
        fields: vec![(
            "partner_of".to_string(),
            OutValue::Texts(holders.iter().map(|(path, _)| path.display().to_string()).collect()),
        )],
    }
}
