use std::path::Path;

use folders::plan::attempt_path;
use folders::FolderError;

use super::folder_error_text;
use crate::lock::{folder_lock_fault_after, folder_lock_fault_line};
use crate::report::Report;

pub(crate) fn with_checkout_lines(
    mut report: Report,
    dir: &Path,
    refusal: Option<&FolderError>,
    checkouts: &[(u32, FolderError)],
    made: u32,
) -> Report {
    if checkouts.is_empty() && made == 0 {
        return report;
    }
    report.lines.splice(0..0, checkouts.iter().map(|(k, error)| {
        format!(
            "the attempt folder {} was made, but its checkout failed: {}",
            attempt_path(dir, *k).display(),
            match folder_lock_fault_line(error) {
                Some(line) => line.trim_end_matches("; nothing ran").to_owned(),
                None => folder_error_text(error, false),
            }
        )
    }));
    if let Some(fault) = checkouts
        .iter()
        .map(|(_, error)| error)
        .chain(refusal)
        .find_map(|error| folder_lock_fault_after(&report.verb, error))
    {
        report.exit = fault.exit;
        report.outcome = fault.outcome;
        report.owner = fault.owner;
        report.next = fault.next;
    }
    report
}
