//! The report of a `ccwuji folder remove <path> --drop` refused because other request folders hold the request as a
//! partner (folders' Dropped::PartnerOf; SPEC-cli 05).

use std::path::PathBuf;

use super::snapshot_moved_lines;
use crate::report::{next_word, ExitCode, OutValue, Report};

/// Exit 3, outcome "refused". Lines: `moved` first when given (a snapshot the drop took before it was refused), then
/// `<zone>/<request> is a partner of <holder>` for each of `holders` (its path, and whether it is present), then
/// "nothing changed", or "nothing else changed" after `moved` (snapshot_moved_lines). Owner: `the folders holding
/// <zone>/<request> as a partner: <path>, <path>`, the holders' paths in order. Field partner_of: the holders' paths.
/// Next, per holder joined by "; ": release it or drop it when present, drop it when gone; then "then repeat
/// this drop". Each holder's path goes in as a fill-in word (report::next_word), so the printed next shows it as one
/// shell word and --json shows it raw.
pub fn partner_of_report(zone: &str, request: &str, holders: &[(PathBuf, bool)], moved: Option<&str>) -> Report {
    let paths: Vec<String> = holders.iter().map(|(path, _)| path.display().to_string()).collect();
    let partners = paths.iter().map(|path| format!("{zone}/{request} is a partner of {path}"));
    let lines = snapshot_moved_lines(moved, partners.chain(["nothing changed".to_string()]).collect(), true);
    let steps: Vec<String> = holders
        .iter()
        .zip(&paths)
        .map(|((_, present), path)| {
            let path = next_word(path);
            let drop = format!("ccwuji folder remove {path} --drop --actor <name>");
            if *present {
                format!("ccwuji folder release {path} --actor <name> or {drop}")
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
        owner: Some(format!("the folders holding {zone}/{request} as a partner: {}", paths.join(", "))),
        next: format!("{}; then repeat this drop", steps.join("; ")),
        fields: vec![("partner_of".to_string(), OutValue::Texts(paths))],
    }
}
