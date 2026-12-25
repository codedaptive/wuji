//! refused_paths_report: `ccwuji need`'s refusal of the paths it cannot add, each with why.

use std::path::Path;

use wuji_types::Oid;

use verbs::report::{path_why_value, ExitCode, OutValue, Report};

/// Exit 3 "refused", owned by this request: one line per refused path in the order given (its why), then
/// `nothing changed`, since the check runs before any lock. next names paths the repository holds at the folder's
/// commit `commit`. Fields refused_paths [{path, why}] and commit.
pub fn refused_paths_report(refused: &[(String, String)], commit: &Oid) -> Report {
    let mut lines: Vec<String> = refused.iter().map(|(_, why)| why.clone()).collect();
    lines.push("nothing changed".to_string());
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some("this request".to_string()),
        next: "ccwuji need with paths the repository holds at this folder's commit".to_string(),
        fields: vec![
            (
                "refused_paths".to_string(),
                OutValue::List(refused.iter().map(|(path, why)| path_why_value(Path::new(path), why)).collect()),
            ),
            ("commit".to_string(), OutValue::Text(commit.as_str().to_string())),
        ],
    }
}
