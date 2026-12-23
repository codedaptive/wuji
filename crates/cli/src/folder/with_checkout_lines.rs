use std::path::Path;

use folders::plan::attempt_path;
use folders::FolderError;

use super::folder_error_text;
use crate::lock::folder_lock_fault_after;
use crate::report::Report;

pub(crate) fn with_checkout_lines(
    mut report: Report,
    dir: &Path,
    refusal: &FolderError,
    checkouts: &[(u32, FolderError)],
) -> Report {
    if checkouts.is_empty() {
        return report;
    }
    report.lines.splice(0..0, checkouts.iter().map(|(k, error)| {
        format!(
            "the attempt folder {} was made, but its checkout failed: {}",
            attempt_path(dir, *k).display(),
            folder_error_text(error, false)
        )
    }));
    if let Some(fault) = checkouts
        .iter()
        .map(|(_, error)| error)
        .chain(std::iter::once(refusal))
        .find_map(|error| folder_lock_fault_after(&report.verb, error))
    {
        report.exit = fault.exit;
        report.outcome = fault.outcome;
        report.owner = fault.owner;
        report.next = fault.next;
    }
    report
}
