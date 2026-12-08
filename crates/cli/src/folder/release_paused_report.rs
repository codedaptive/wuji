//! release_paused_report: `ccwuji folder release` on a request whose join is paused on a conflict (SPEC-cli 05).

use std::path::Path;

use crate::report::{ExitCode, Report};

/// Exit 3 "refused" for the request folder at `folder`: "its join is paused on a conflict", then "nothing moved";
/// owned by that request; next the same release once the join is resolved.
pub fn release_paused_report(folder: &Path) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["its join is paused on a conflict".to_string(), "nothing moved".to_string()],
        owner: Some(format!("the request in {}", folder.display())),
        next: format!("ccwuji folder release {} --actor <name> once that join is resolved", folder.display()),
        fields: Vec::new(),
    }
}
