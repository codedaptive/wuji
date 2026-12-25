use std::path::Path;

use verbs::report::{next_word, ExitCode, OutValue, Report};

pub(crate) fn parent_unsaved_report(parent: &str, path: &Path) -> Report {
    let shown = path.display().to_string();
    Report {
        verb: "join".to_string(),
        exit: ExitCode::Refused,
        outcome: "checked-out".to_string(),
        lines: vec![format!(
            "{parent} is checked out in checkout {shown}, which has unsaved changes, so moving it would leave them \
             behind the branch"
        )],
        owner: Some(format!("whoever works in {shown}")),
        next: format!("cd {} && ccwuji save, then repeat the same command", next_word(&shown)),
        fields: vec![
            ("branch".to_string(), OutValue::Text(parent.to_string())),
            ("checked_out".to_string(), OutValue::Texts(vec![shown])),
        ],
    }
}
