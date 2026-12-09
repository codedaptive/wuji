//! with_settled: a land answer's report with the receipt paths settled to reach it (SPEC-cli 01, `receipts`).
//! squash, would-merge and land build it here, in report/, the lowest level covering the three.

use std::path::PathBuf;

use super::{OutValue, Report};

/// `report` with the field `settled` pushed (the paths as text, in the order given; an empty list when none
/// settled) and, when any settled, the line `settled <n> receipt paths to <onto>` after its lines. Nothing else
/// changes.
pub(crate) fn with_settled(mut report: Report, settled: &[PathBuf], onto: &str) -> Report {
    if !settled.is_empty() {
        report.lines.push(format!("settled {} receipt paths to {onto}", settled.len()));
    }
    let paths = settled.iter().map(|path| path.display().to_string()).collect();
    report.fields.push(("settled".to_string(), OutValue::Texts(paths)));
    report
}
