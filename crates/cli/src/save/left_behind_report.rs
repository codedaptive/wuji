use std::path::{Path, PathBuf};

use verbs::report::{ExitCode, OutValue, Report};

pub(crate) fn left_behind_report(verb: &str, folder: &Path, branch: &str, in_the_way: &[PathBuf]) -> Report {
    let shown = folder.display();
    let paths: Vec<String> = in_the_way.iter().map(|path| path.display().to_string()).collect();
    let mut lines = vec![format!(
        "{shown} is behind {branch}: a join moved {branch} and the folder's files have not followed yet"
    )];
    lines.extend(paths.iter().cloned());
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "left-behind".to_string(),
        lines,
        owner: Some(format!("whoever works in {shown}")),
        next: "repeat this command: the folder finishes its move first".to_string(),
        fields: vec![
            ("folder".to_string(), OutValue::Text(shown.to_string())),
            ("branch".to_string(), OutValue::Text(branch.to_string())),
            ("paths".to_string(), OutValue::Texts(paths)),
        ],
    }
}
