use std::path::Path;

use wuji_types::Oid;

use verbs::report::{path_why_value, ExitCode, Holder, OutValue, Report};

pub fn refused_paths_report(refused: &[(String, String)], commit: &Oid, holder: Holder) -> Report {
    let mut lines: Vec<String> = refused.iter().map(|(_, why)| why.clone()).collect();
    lines.push("nothing changed".to_string());
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(holder.owner().to_string()),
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
