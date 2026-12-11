//! moot_paths: the conflicted or overlapping paths a record names (SPEC-cli 01, "The MOOT-aware mode").

use super::report_field;
use crate::report::{OutValue, Report};

/// The spec's cap on a record's `paths`.
const KEPT: usize = 50;

/// The paths and how many were left out: `noted` (overlap's pair paths) when not empty; else, for a join or a
/// resolve, the report's `files` member; else none. The first 50 are kept, in order.
pub fn moot_paths(report: &Report, noted: &[String]) -> (Vec<String>, u64) {
    let paths: &[String] = match report_field(report, "files") {
        _ if !noted.is_empty() => noted,
        Some(OutValue::Texts(files)) if matches!(report.verb.as_str(), "join" | "resolve") => files,
        _ => &[],
    };
    (paths.iter().take(KEPT).cloned().collect(), paths.len().saturating_sub(KEPT) as u64)
}
