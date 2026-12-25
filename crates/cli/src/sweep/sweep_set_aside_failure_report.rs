use wuji_types::{FolderError, SweepBuildOutcome, SweptRefs};

use super::sweep_unreleased_report;
use verbs::report::Report;
use crate::upkeep::folders_error_report;

pub fn sweep_set_aside_failure_report(
    swept: &SweptRefs,
    build: Option<&SweepBuildOutcome>,
    error: &FolderError,
) -> Report {
    sweep_unreleased_report(swept, build, folders_error_report("sweep", error))
}
