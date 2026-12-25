use std::path::Path;

use wuji_types::FolderRecord;

use super::dropped_object;
use verbs::report::{ExitCode, OutValue, Report};

pub fn force_removed_report(
    path: &Path,
    record: &FolderRecord,
    present: bool,
    branch: Option<&str>,
    snapshot: Option<&str>,
) -> Report {
    let (root, dropped) = dropped_object(branch, snapshot);
    let path = path.display().to_string();
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "removed".to_string(),
        lines: vec![format!("removed {path} by --force: its work is kept at {root}")],
        owner: None,
        next: "nothing more for this folder; its kept refs go only by ccwuji sweep --ref <full ref name>".to_string(),
        fields: vec![
            ("path".to_string(), OutValue::Text(path)),
            ("zone".to_string(), OutValue::Text(record.zone.clone())),
            ("request".to_string(), record.request.clone().map_or(OutValue::Null, OutValue::Text)),
            ("presence".to_string(), OutValue::Text(if present { "present" } else { "gone" }.to_string())),
            ("dropped".to_string(), dropped),
        ],
    }
}
