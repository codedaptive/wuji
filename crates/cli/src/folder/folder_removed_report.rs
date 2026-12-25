use std::path::Path;

use wuji_types::{ContentOn, FolderRecord, Removed};

use verbs::report::{ExitCode, OutValue, Report};

pub fn folder_removed_report(path: &Path, record: &FolderRecord, removed: &Removed) -> Report {
    let path = path.display();
    let zone = &record.zone;
    let mut next = "nothing more for this request".to_string();
    let (line, presence, kept_field) = match removed {
        Removed::Present { kept: None } => {
            let what = match record.request.as_deref() {
                Some(request) => format!("the request folder of request {request} in zone {zone}"),
                None => format!("the folder in zone {zone}"),
            };
            (format!("removed {what} at {path}, with its branch and its snapshot ref"), "present", OutValue::Null)
        }
        Removed::Gone { kept: None, .. } => (
            format!("removed {path}: its folder was already gone; its worktree entry, branch and snapshot ref are removed"),
            "gone",
            OutValue::Null,
        ),
        Removed::Present { kept: Some(kept) } | Removed::Gone { kept: Some(kept), .. } => {
            let on = match kept.on {
                ContentOn::Zone => "zone",
                ContentOn::Origin => "origin",
            };
            let (presence, gone) = match removed {
                Removed::Present { .. } => ("present", ""),
                Removed::Gone { .. } => ("gone", "its folder was already gone; "),
            };
            next.push_str("; its kept refs go only by ccwuji sweep --ref <full ref name>");
            (
                format!(
                    "removed {path}: {gone}its changes are on {on}; its branch tip is kept at {}",
                    kept.ref_name
                ),
                presence,
                OutValue::Object(vec![
                    ("ref".to_string(), OutValue::Text(kept.ref_name.clone())),
                    ("on".to_string(), OutValue::Text(on.to_string())),
                ]),
            )
        }
    };
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "removed".to_string(),
        lines: vec![line],
        owner: None,
        next,
        fields: vec![
            ("path".to_string(), OutValue::Text(path.to_string())),
            ("zone".to_string(), OutValue::Text(zone.clone())),
            ("request".to_string(), record.request.clone().map_or(OutValue::Null, OutValue::Text)),
            ("presence".to_string(), OutValue::Text(presence.to_string())),
            ("kept".to_string(), kept_field),
        ],
    }
}
