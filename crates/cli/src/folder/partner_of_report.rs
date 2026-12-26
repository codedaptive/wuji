use std::path::PathBuf;

use super::snapshot_moved_lines;
use verbs::report::{next_word, ExitCode, OutValue, Report};
use wuji_types::landing_name;

pub fn partner_of_report(zone: &str, request: &str, holders: &[(PathBuf, bool)], moved: Option<&str>) -> Report {
    let label = landing_name(zone, Some(request));
    let paths: Vec<String> = holders.iter().map(|(path, _)| path.display().to_string()).collect();
    let partners = paths.iter().map(|path| format!("{label} is a partner of {path}"));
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
        owner: Some(format!("the folders holding {label} as a partner: {}", paths.join(", "))),
        next: format!("{}; then repeat this drop", steps.join("; ")),
        fields: vec![("partner_of".to_string(), OutValue::Texts(paths))],
    }
}
