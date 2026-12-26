use std::path::Path;

use super::{ExitCode, OutValue, Report};

pub fn folder_gone_report(verb: &str, folder: &Path, earlier: Vec<String>) -> Report {
    let shown = folder.display();
    let unchanged = if earlier.is_empty() { "nothing changed" } else { "nothing else changed" };
    let mut lines = earlier;
    lines.push(format!("no folder at {shown}; {unchanged}"));
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "folder-gone".to_string(),
        lines,
        owner: Some("whoever gave the folder".to_string()),
        next: format!(
            "nothing to do here: there is no folder at {shown}; ccwuji disk lists the folders that stand"
        ),
        fields: vec![("folder".to_string(), OutValue::Text(shown.to_string()))],
    }
}
