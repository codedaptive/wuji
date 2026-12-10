//! The report of a `ccwuji folder remove <path> --drop` that dropped a request folder and kept its work (SPEC-cli 05).

use std::path::Path;

use crate::report::{ExitCode, OutValue, Report};

/// Exit 0, outcome "dropped". `branch` and `snapshot` are the full names of the refs kept (at least one is Some); the
/// kept ref is their common prefix, the name with its last segment cut. The line is `dropped <zone>/<request>: its
/// folder is removed and its work kept at <ref>/ (<what>)`, <what> the kept leaves (`branch`, `snapshot`) joined by
/// ", ". Fields: path, zone, request, presence ("present" or "gone"), dropped {ref, branch, snapshot}, each leaf
/// null when not kept. Next: the kept refs go only by `ccwuji sweep --ref`.
pub fn request_dropped_report(
    path: &Path,
    zone: &str,
    request: &str,
    present: bool,
    branch: Option<&str>,
    snapshot: Option<&str>,
) -> Report {
    let kept = branch.or(snapshot).unwrap_or_default();
    let root = kept.rsplit_once('/').map_or(kept, |(root, _)| root);
    let leaves: Vec<&str> = [("branch", branch), ("snapshot", snapshot)]
        .into_iter()
        .filter_map(|(leaf, name)| name.map(|_| leaf))
        .collect();
    let text = |name: Option<&str>| name.map_or(OutValue::Null, |name| OutValue::Text(name.to_string()));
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
            (
                "dropped".to_string(),
                OutValue::Object(vec![
                    ("ref".to_string(), OutValue::Text(root.to_string())),
                    ("branch".to_string(), text(branch)),
                    ("snapshot".to_string(), text(snapshot)),
                ]),
            ),
        ],
    }
}
