use std::path::Path;

use wuji_types::ListedRecord;

use super::{dropped_object, record_fields, record_name};
use verbs::report::{ExitCode, OutValue, Report};

pub fn request_dropped_report(
    path: &Path,
    record: &ListedRecord,
    present: bool,
    branch: Option<&str>,
    snapshot: Option<&str>,
) -> Report {
    let (root, dropped) = dropped_object(branch, snapshot);
    let leaves: Vec<&str> = [("branch", branch), ("snapshot", snapshot)]
        .into_iter()
        .filter_map(|(leaf, name)| name.map(|_| leaf))
        .collect();
    let what = match record {
        ListedRecord::Folder(_) => "request",
        ListedRecord::Checkout(_) => "checkout",
    };
    let [first, second] = record_fields(record);
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "dropped".to_string(),
        lines: vec![format!(
            "dropped {}: its folder is removed and its work kept at {root}/ ({})",
            record_name(record),
            leaves.join(", ")
        )],
        owner: None,
        next: format!("nothing more for this {what}; its kept refs go only by ccwuji sweep --ref <full ref name>"),
        fields: vec![
            ("path".to_string(), OutValue::Text(path.display().to_string())),
            first,
            second,
            ("presence".to_string(), OutValue::Text(if present { "present" } else { "gone" }.to_string())),
            ("dropped".to_string(), dropped),
        ],
    }
}
