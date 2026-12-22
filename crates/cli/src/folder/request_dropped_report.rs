use std::path::Path;

use super::dropped_object;
use crate::report::{ExitCode, OutValue, Report};

pub fn request_dropped_report(
    path: &Path,
    zone: &str,
    request: &str,
    present: bool,
    branch: Option<&str>,
    snapshot: Option<&str>,
) -> Report {
    let (root, dropped) = dropped_object(branch, snapshot);
    let leaves: Vec<&str> = [("branch", branch), ("snapshot", snapshot)]
        .into_iter()
        .filter_map(|(leaf, name)| name.map(|_| leaf))
        .collect();
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "dropped".to_string(),
        lines: vec![format!(
            "dropped {zone}/{request}: its folder is removed and its work kept at {root}/ ({})",
            leaves.join(", ")
        )],
        owner: None,
        next: "nothing more for this request; its kept refs go only by ccwuji sweep --ref <full ref name>".to_string(),
        fields: vec![
            ("path".to_string(), OutValue::Text(path.display().to_string())),
            ("zone".to_string(), OutValue::Text(zone.to_string())),
            ("request".to_string(), OutValue::Text(request.to_string())),
            ("presence".to_string(), OutValue::Text(if present { "present" } else { "gone" }.to_string())),
            ("dropped".to_string(), dropped),
        ],
    }
}
