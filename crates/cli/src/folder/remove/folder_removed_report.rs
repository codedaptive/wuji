use std::path::Path;

use wuji_types::{ContentOn, ListedRecord, Removed};

use super::record_fields;
use verbs::report::{ExitCode, OutValue, Report};
use verbs::context::branch_short_name;

pub fn folder_removed_report(path: &Path, record: &ListedRecord, removed: &Removed) -> Report {
    let path = path.display();
    let mut next = match record {
        ListedRecord::Folder(_) => "nothing more for this request",
        ListedRecord::Checkout(_) => "nothing more for this checkout",
    }
    .to_string();
    let (line, presence, kept_field) = match removed {
        Removed::Present { kept: None } => {
            let what = match record {
                ListedRecord::Checkout(checkout) => {
                    format!("the checkout of {} on {}", branch_short_name(&checkout.parent), branch_short_name(&checkout.branch))
                }
                ListedRecord::Folder(folder) => match folder.request.as_deref() {
                    Some(request) => format!("the request folder of request {request} in zone {}", folder.zone),
                    None => format!("the folder in zone {}", folder.zone),
                },
            };
            (format!("removed {what} at {path}, with its branch and its snapshot ref"), "present", OutValue::Null)
        }
        Removed::Gone { kept: None, .. } => (
            format!("removed {path}: its folder was already gone; its worktree entry, branch and snapshot ref are removed"),
            "gone",
            OutValue::Null,
        ),
        Removed::Present { kept: Some(kept) } | Removed::Gone { kept: Some(kept), .. } => {
            let (place, on) = match (kept.on, record) {
                (ContentOn::Parent | ContentOn::Zone, ListedRecord::Checkout(checkout)) => {
                    (branch_short_name(&checkout.parent), "parent")
                }
                (ContentOn::Zone, ListedRecord::Folder(_)) => ("zone", "zone"),
                (ContentOn::Parent, ListedRecord::Folder(_)) => ("parent", "parent"),
                (ContentOn::Origin, _) => ("origin", "origin"),
            };
            let (presence, gone) = match removed {
                Removed::Present { .. } => ("present", ""),
                Removed::Gone { .. } => ("gone", "its folder was already gone; "),
            };
            next.push_str("; its kept refs go only by ccwuji sweep --ref <full ref name>");
            (
                format!(
                    "removed {path}: {gone}its changes are on {place}; its branch tip is kept at {}",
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
    let [first, second] = record_fields(record);
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Done,
        outcome: "removed".to_string(),
        lines: vec![line],
        owner: None,
        next,
        fields: vec![
            ("path".to_string(), OutValue::Text(path.to_string())),
            first,
            second,
            ("presence".to_string(), OutValue::Text(presence.to_string())),
            ("kept".to_string(), kept_field),
        ],
    }
}
