use std::path::Path;

use folders::plan::attempt_path;
use folders::FolderError;

use super::folder_error_text;
use crate::report::Report;

pub(crate) fn with_checkout_lines(mut report: Report, dir: &Path, checkouts: &[(u32, FolderError)]) -> Report {
    report.lines.splice(0..0, checkouts.iter().map(|(k, error)| {
        format!(
            "the attempt folder {} was made, but its checkout failed: {}",
            attempt_path(dir, *k).display(),
            folder_error_text(error, false)
        )
    }));
    report
}
