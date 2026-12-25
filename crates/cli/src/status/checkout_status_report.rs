use verbs::report::{ExitCode, OutValue, Report};

use super::CheckoutStatus;

pub(crate) fn checkout_status_report(status: &CheckoutStatus) -> Report {
    let CheckoutStatus { branch, parent, base, parent_tip, commits_above_base } = status;
    let parent_moved = parent_tip != base;
    let moved = if parent_moved { "has moved" } else { "has not moved" };
    Report {
        verb: "status".to_string(),
        exit: ExitCode::Done,
        outcome: "checkout".to_string(),
        lines: vec![
            format!("branch: {branch}"),
            format!("parent: {parent}"),
            format!("base: {base}"),
            format!("parent tip: {parent_tip}"),
            format!("commits above the base: {commits_above_base}"),
            format!("{parent} {moved} since the base"),
        ],
        owner: None,
        next: "nothing to do".to_string(),
        fields: vec![
            ("branch".to_string(), OutValue::Text(branch.clone())),
            ("parent".to_string(), OutValue::Text(parent.clone())),
            ("base".to_string(), OutValue::Text(base.to_string())),
            ("parent_tip".to_string(), OutValue::Text(parent_tip.to_string())),
            ("commits_above_base".to_string(), OutValue::Number(*commits_above_base as u64)),
            ("parent_moved".to_string(), OutValue::Bool(parent_moved)),
        ],
    }
}
