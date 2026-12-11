//! need_report: the report of the paths `ccwuji need` added to a request folder, or found already needed.

use crate::report::{ExitCode, OutValue, Report};

/// Exit 0. For each of `paths` in order: `added <path> to this folder` when it is in `added`, else `<path> was
/// already needed by this folder`; then, when it is in `gaps` (outside the work order), `<path> is outside the work
/// order: recorded as a gap`. Outcome "needed" when any path was added, else "already-done". Field paths
/// [{path, added, gap}]; `next` is the step status gives.
pub fn need_report(paths: &[String], added: &[String], gaps: &[String], next: String) -> Report {
    let mut lines = Vec::new();
    let mut items = Vec::new();
    for path in paths {
        let is_added = added.contains(path);
        let is_gap = gaps.contains(path);
        lines.push(if is_added {
            format!("added {path} to this folder")
        } else {
            format!("{path} was already needed by this folder")
        });
        if is_gap {
            lines.push(format!("{path} is outside the work order: recorded as a gap"));
        }
        items.push(OutValue::Object(vec![
            ("path".to_string(), OutValue::Text(path.clone())),
            ("added".to_string(), OutValue::Bool(is_added)),
            ("gap".to_string(), OutValue::Bool(is_gap)),
        ]));
    }
    let outcome = if paths.iter().any(|path| added.contains(path)) { "needed" } else { "already-done" };
    Report {
        verb: "need".to_string(),
        exit: ExitCode::Done,
        outcome: outcome.to_string(),
        lines,
        owner: None,
        next,
        fields: vec![("paths".to_string(), OutValue::List(items))],
    }
}
