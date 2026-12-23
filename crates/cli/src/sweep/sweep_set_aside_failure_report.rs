use folders::{FolderError, SweepBuildOutcome, SweptRefs};

use super::sweep_unreleased_report;
use crate::report::Report;
use crate::upkeep::folders_error_report;

pub fn sweep_set_aside_failure_report(
    swept: &SweptRefs,
    build: Option<&SweepBuildOutcome>,
    error: &FolderError,
) -> Report {
    sweep_unreleased_report(swept, build, folders_error_report("sweep", error))
}
