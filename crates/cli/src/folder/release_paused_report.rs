//! release_paused_report: `ccwuji folder release` on a request whose join is paused on a conflict (SPEC-cli 05).

use std::path::Path;

use crate::report::{next_word, ExitCode, Report};

/// Exit 3 "refused" for the request folder at `folder`: "its join is paused on a conflict", then "nothing moved";
/// owned by that request; next the same release once the join is resolved, the folder going in as a fill-in word
/// (report::next_word), so the printed next shows it as one shell word and --json shows it raw.
pub fn release_paused_report(folder: &Path) -> Report {
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["its join is paused on a conflict".to_string(), "nothing moved".to_string()],
        owner: Some(format!("the request in {}", folder.display())),
        next: format!(
            "ccwuji folder release {} --actor <name> once that join is resolved",
            next_word(&folder.display().to_string())
        ),
        fields: Vec::new(),
    }
}
